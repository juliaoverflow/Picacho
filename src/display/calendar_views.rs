//! Calendar and Contacts as views of their own beside the mail (from the
//! sidebar on desktop and from Mailboxes on phones), the calendar's Day and
//! Week hour-by-hour time grids, its Multi-week and Month grids and Year of
//! months beside its agenda, events dragged to another time or day (or
//! their end dragged) on desktops, and a full custom repeat rule editor for
//! Daily, Weekly, Monthly and Yearly events. Emails and tasks dropped on
//! the grids block out focus time for them, and the time grid shows a
//! second time zone beside its hours (`time_blocks.rs`).
use super::*;
use chrono::{Datelike, Duration as Days, Local, NaiveDate, TimeZone, Timelike};

/// Height of one hour in the Day and Week time grids, in logical pixels.
pub(super) const HOUR_HEIGHT: f32 = 52.;
/// Width of the left hour-label gutter in the Day and Week time grids.
const GUTTER_WIDTH: f32 = 52.;
/// Minimum visual height of a timed event block so short events stay readable.
const MIN_EVENT_HEIGHT: f32 = 22.;
/// Visible viewport height of the scrollable 24-hour grid.
const GRID_VIEWPORT_HEIGHT: f32 = 560.;
/// A day's column in a phone's Week view, which scrolls sideways.
const PHONE_DAY_WIDTH: f32 = 96.;
/// A tablet with at least this much room across lays the calendar out as
/// the desktop does (a week's seven columns, the month's cells with their
/// events, 4 Weeks); with less, as a phone.
const TABLET_CALENDAR: f32 = 600.;
/// How many weeks the Multi-week view shows.
const MULTI_WEEKS: usize = 4;
/// What a dragged event's times snap to, in seconds.
const SNAP: i64 = 15 * 60;

/// A view in place of the message list and reader.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(super) enum AppView {
    Calendar,
    Contacts,
    Tasks,
    /// Notes of their own, in notebooks (`notes.rs`).
    Notes,
    /// The attachment browser (`attachments.rs`).
    Attachments,
    /// Local Folders, mail kept on this computer (`local_folders.rs`).
    LocalFolders,
    /// Search Everything (`everywhere.rs`).
    Search,
}

impl MailApp {
    /// Whether the calendar is laid out for a phone's width: on a phone,
    /// and on a tablet without room for the desktop's grids.
    pub(super) fn calendar_compact(&self) -> bool {
        self.mobile.on && self.mobile.pane_room < TABLET_CALENDAR
    }
}

impl AppView {
    /// Its name, as the sidebar and a tab showing it say.
    pub(super) fn label(self) -> &'static str {
        match self {
            AppView::Calendar => t!("calendar-views-calendar"),
            AppView::Tasks => t!("calendar-views-tasks"),
            AppView::Notes => t!("notes-notes"),
            AppView::Contacts => t!("calendar-views-contacts"),
            AppView::Attachments => t!("attachments-attachments"),
            AppView::LocalFolders => t!("local-folders-title"),
            AppView::Search => t!("everywhere-title"),
        }
    }
    /// Its icon, as the sidebar and a tab showing it draw.
    pub(super) fn icon(self) -> &'static str {
        match self {
            AppView::Calendar => "calendar",
            AppView::Tasks => "tasks",
            AppView::Notes => "notebook-pen",
            AppView::Contacts => "contact",
            AppView::Attachments => "paperclip",
            AppView::LocalFolders => "hard-drive",
            AppView::Search => "search",
        }
    }
    /// Its color: its icon's in the sidebar, and its page's.
    pub(super) fn hue(self) -> Hue {
        match self {
            AppView::Calendar => Hue::Red,
            AppView::Tasks => Hue::Blue,
            AppView::Notes => Hue::Amber,
            AppView::Contacts => Hue::Violet,
            AppView::Attachments => Hue::Orange,
            AppView::LocalFolders => Hue::Teal,
            AppView::Search => Hue::Sky,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum CalendarView {
    #[default]
    Agenda,
    Day,
    Week,
    /// Several weeks (`MULTI_WEEKS`) from the anchor's, a week a step.
    MultiWeek,
    Month,
    /// The anchor's year, its twelve months.
    Year,
}

/// The days a view shows: its first and how many. The agenda's is the
/// anchor alone (it lists what's coming up instead), the year's every day
/// of the year.
pub(super) fn period(view: CalendarView, anchor: NaiveDate) -> (NaiveDate, usize) {
    let week_of = |d: NaiveDate| d - Days::days(d.weekday().num_days_from_monday() as i64);
    match view {
        CalendarView::Day | CalendarView::Agenda => (anchor, 1),
        CalendarView::Week => (week_of(anchor), 7),
        CalendarView::MultiWeek => (week_of(anchor), 7 * MULTI_WEEKS),
        CalendarView::Month => (week_of(anchor.with_day(1).unwrap_or(anchor)), 42),
        CalendarView::Year => {
            let first = NaiveDate::from_ymd_opt(anchor.year(), 1, 1).unwrap_or(anchor);
            let next = NaiveDate::from_ymd_opt(anchor.year() + 1, 1, 1).unwrap_or(anchor);
            (first, (next - first).num_days().max(1) as usize)
        }
    }
}

/// An event being dragged in the calendar: on the time grid to another
/// time (or, `resize`, its end to another), onto another day's cell in the
/// grids of days.
#[derive(Clone)]
pub(super) struct EventDrag {
    /// Which drag this is: the grid's preview (`GridDrag`) is of one.
    key: u64,
    uid: String,
    occurrence: Option<i64>,
    start: i64,
    end: i64,
    all_day: bool,
    resize: bool,
    /// The day it was taken from (its cell's, or its column's).
    from_day: NaiveDate,
    /// When the top of its block on the time grid is: its start, or the
    /// column's midnight for one that started the day before.
    top: i64,
    /// Where in its block it was taken, below its top (pixels): set as the
    /// drag starts.
    grab: Rc<std::cell::Cell<f32>>,
    label: String,
}

/// Each `EventDrag` made while drawing gets a key of its own.
static DRAG_KEYS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);

/// Where the event being dragged on the time grid would go, as the pointer
/// is now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct GridDrag {
    key: u64,
    uid: String,
    occurrence: Option<i64>,
    label: String,
    day: NaiveDate,
    pub(super) start: i64,
    pub(super) end: i64,
}

/// An event dropped somewhere else, shown there until it is saved.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Moving {
    uid: String,
    occurrence: Option<i64>,
    start: i64,
    end: i64,
}

/// What follows the pointer while an event is dragged between days (on
/// the time grid the event's place in the grid shows it instead).
pub(super) struct EventDragPreview {
    label: SharedString,
    c: Colors,
    offset: Point<Pixels>,
    shown: bool,
}
impl Render for EventDragPreview {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let c = self.c;
        if !self.shown {
            return div();
        }
        div()
            .pl(px((f32::from(self.offset.x) - 12.).max(0.)))
            .pt(px((f32::from(self.offset.y) - 10.).max(0.)))
            .child(
                div()
                    .h(px(26.))
                    .max_w(px(240.))
                    .px_2()
                    .flex()
                    .items_center()
                    .gap_2()
                    .rounded(px(radius_sm()))
                    .bg(rgb(c.raised))
                    .border_1()
                    .border_color(rgb(c.accent))
                    .shadow_md()
                    .text_size(c.ts(12.))
                    .text_color(rgb(c.text))
                    .child(icon_el("calendar", 13., c.accent))
                    .child(div().min_w_0().truncate().child(self.label.clone())),
            )
    }
}

/// `ts` moved by `days` whole days of the local calendar, keeping its
/// time of day (across a daylight saving change too). All-day events'
/// midnights (UTC) move by whole days of 24 hours.
fn shift_days(ts: i64, days: i64, all_day: bool) -> i64 {
    if all_day {
        return ts + days * 86_400;
    }
    Local
        .timestamp_opt(ts, 0)
        .single()
        .and_then(|t| {
            Local
                .from_local_datetime(&(t.naive_local() + Days::days(days)))
                .earliest()
        })
        .map_or(ts + days * 86_400, |t| t.timestamp())
}

/// The day `e` is drawn from in a grid of days: its start's (local, or
/// its date for an all-day event).
fn start_day(e: &crate::sync::ical::Event) -> Option<NaiveDate> {
    if e.all_day {
        chrono::DateTime::from_timestamp(e.start, 0).map(|t| t.date_naive())
    } else {
        Local
            .timestamp_opt(e.start, 0)
            .single()
            .map(|t| t.date_naive())
    }
}

/// The time at `y` pixels down day `day`'s column of the time grid.
pub(super) fn time_at(day: NaiveDate, y: f32) -> i64 {
    let from = day_start(day);
    let span = (day_start(day + Days::days(1)) - from).max(1) as f32;
    from + ((y / (24. * HOUR_HEIGHT)).clamp(0., 1.) * span) as i64
}

/// `ts` to the nearest `SNAP`.
pub(super) fn snapped(ts: i64) -> i64 {
    (ts + SNAP / 2).div_euclid(SNAP) * SNAP
}

/// Where dragging `d` with the pointer at `y` pixels down `day`'s column
/// puts it: moved so the place it was taken stays under the pointer, or
/// (resizing) ending at the pointer, at least `SNAP` after its start.
fn dragged_to(d: &EventDrag, day: NaiveDate, y: f32) -> (i64, i64) {
    let at = time_at(day, y);
    if d.resize {
        return (d.start, snapped(at).max(d.start + SNAP));
    }
    let grabbed = d.top + (d.grab.get() / HOUR_HEIGHT * 3600.) as i64;
    let start = snapped(d.start + (at - grabbed));
    (start, start + (d.end - d.start))
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Freq {
    Daily,
    #[default]
    Weekly,
    Monthly,
    Yearly,
}
impl Freq {
    fn key(self) -> &'static str {
        match self {
            Self::Daily => "DAILY",
            Self::Weekly => "WEEKLY",
            Self::Monthly => "MONTHLY",
            Self::Yearly => "YEARLY",
        }
    }
    fn unit(self) -> &'static str {
        match self {
            Self::Daily => "days",
            Self::Weekly => "weeks",
            Self::Monthly => "months",
            Self::Yearly => "years",
        }
    }
}

/// How a Monthly or Yearly custom repeat chooses which day(s) it lands on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum PatternMode {
    /// Specific day(s) of the month (`BYMONTHDAY`, e.g. 15 or -1 for last day).
    #[default]
    OnDayOfMonth,
    /// An ordinal weekday/day (e.g. 2nd Tuesday, last Friday, last weekday).
    OnNthWeekday,
}

/// Ordinal for `PatternMode::OnNthWeekday`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Ordinal {
    #[default]
    First,
    Second,
    Third,
    Fourth,
    Last,
}
impl Ordinal {
    const ALL: [Self; 5] = [
        Self::First,
        Self::Second,
        Self::Third,
        Self::Fourth,
        Self::Last,
    ];
    fn label(self) -> &'static str {
        match self {
            Self::First => t!("calendar-views-first"),
            Self::Second => t!("calendar-views-second"),
            Self::Third => t!("calendar-views-third"),
            Self::Fourth => t!("calendar-views-fourth"),
            Self::Last => t!("calendar-views-last"),
        }
    }
    fn pos(self) -> i32 {
        match self {
            Self::First => 1,
            Self::Second => 2,
            Self::Third => 3,
            Self::Fourth => 4,
            Self::Last => -1,
        }
    }
    fn from_pos(n: i32) -> Option<Self> {
        match n {
            1 => Some(Self::First),
            2 => Some(Self::Second),
            3 => Some(Self::Third),
            4 => Some(Self::Fourth),
            -1 => Some(Self::Last),
            _ => None,
        }
    }
}

/// Day target for `PatternMode::OnNthWeekday`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum NthTarget {
    #[default]
    Mon,
    Tue,
    Wed,
    Thu,
    Fri,
    Sat,
    Sun,
    Day,
    Weekday,
    Weekend,
}
impl NthTarget {
    const ALL: [Self; 10] = [
        Self::Mon,
        Self::Tue,
        Self::Wed,
        Self::Thu,
        Self::Fri,
        Self::Sat,
        Self::Sun,
        Self::Day,
        Self::Weekday,
        Self::Weekend,
    ];
    fn label(self) -> &'static str {
        match self {
            Self::Mon => t!("calendar-views-mon"),
            Self::Tue => t!("calendar-views-tue"),
            Self::Wed => t!("calendar-views-wed"),
            Self::Thu => t!("calendar-views-thu"),
            Self::Fri => t!("calendar-views-fri"),
            Self::Sat => t!("calendar-views-sat"),
            Self::Sun => t!("calendar-views-sun"),
            Self::Day => t!("calendar-views-day"),
            Self::Weekday => t!("calendar-views-weekday"),
            Self::Weekend => t!("calendar-views-weekend-day"),
        }
    }
    fn weekday_code(self) -> Option<&'static str> {
        Some(match self {
            Self::Mon => "MO",
            Self::Tue => "TU",
            Self::Wed => "WE",
            Self::Thu => "TH",
            Self::Fri => "FR",
            Self::Sat => "SA",
            Self::Sun => "SU",
            _ => return None,
        })
    }
    fn from_chrono(d: chrono::Weekday) -> Self {
        match d {
            chrono::Weekday::Mon => Self::Mon,
            chrono::Weekday::Tue => Self::Tue,
            chrono::Weekday::Wed => Self::Wed,
            chrono::Weekday::Thu => Self::Thu,
            chrono::Weekday::Fri => Self::Fri,
            chrono::Weekday::Sat => Self::Sat,
            chrono::Weekday::Sun => Self::Sun,
        }
    }
}

/// What a custom repeat does in a year or month without its date (RFC
/// 7529 SKIP): 29 February, 30 Heshvan, a leap month.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum SkipMode {
    #[default]
    Omit,
    Backward,
    Forward,
}
impl SkipMode {
    fn of(skip: &str) -> Self {
        match skip.trim().to_ascii_uppercase().as_str() {
            "BACKWARD" => Self::Backward,
            "FORWARD" => Self::Forward,
            _ => Self::Omit,
        }
    }
    fn key(self) -> Option<&'static str> {
        match self {
            Self::Omit => None,
            Self::Backward => Some("BACKWARD"),
            Self::Forward => Some("FORWARD"),
        }
    }
}

/// The calendar systems a custom repeat offers (RFC 7529 RSCALE, by CLDR
/// name), Gregorian first. Buddhist, Japanese and Minguo years have
/// Gregorian months and days, so repeat the same.
pub(super) const SCALES: [&str; 11] = [
    "gregorian",
    "chinese",
    "dangi",
    "hebrew",
    "islamic-civil",
    "islamic-umalqura",
    "persian",
    "ethiopic",
    "coptic",
    "indian",
    "julian",
];

fn is_gregorian(scale: &str) -> bool {
    scale.is_empty() || scale.eq_ignore_ascii_case("gregorian")
}

/// How a custom repeat ends.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Ends {
    #[default]
    Never,
    After,
    On,
}

/// The days of the week, Monday first: their RFC 5545 codes and short names.
pub(super) fn weekday_names() -> [(&'static str, &'static str); 7] {
    [
        ("MO", t!("calendar-views-mon")),
        ("TU", t!("calendar-views-tue")),
        ("WE", t!("calendar-views-wed")),
        ("TH", t!("calendar-views-thu")),
        ("FR", t!("calendar-views-fri")),
        ("SA", t!("calendar-views-sat")),
        ("SU", t!("calendar-views-sun")),
    ]
}

/// The months' short names, January first.
fn month_names() -> [&'static str; 12] {
    [
        t!("calendar-views-jan"),
        t!("calendar-views-feb"),
        t!("calendar-views-mar"),
        t!("calendar-views-apr"),
        t!("calendar-views-may"),
        t!("calendar-views-jun"),
        t!("calendar-views-jul"),
        t!("calendar-views-aug"),
        t!("calendar-views-sep"),
        t!("calendar-views-oct"),
        t!("calendar-views-nov"),
        t!("calendar-views-dec"),
    ]
}

#[derive(Clone, Debug, PartialEq)]
pub(super) enum CalAction {
    Open(AppView),
    Close,
    View(CalendarView),
    Previous,
    Next,
    Today,
    /// Shows this day (from the month grid).
    OpenDay(NaiveDate),
    /// Shows this day's month (from the year).
    OpenMonth(NaiveDate),
    /// Prints the period shown.
    Print,
    /// Moves an event (its UID, and the repeat's original start for one
    /// repeat of a repeating event) to start and end at these times.
    MoveEvent {
        uid: String,
        occurrence: Option<i64>,
        start: i64,
        end: i64,
    },
    /// Shows the view's settings (Calendar's or Contacts') in place of
    /// the view, or hides them.
    Manage(bool),
    /// Shows the Day view a column for each calendar, or one for all.
    Split(bool),
    /// Shows or hides the custom repeat form.
    Custom(bool),
    Freq(Freq),
    ToggleDay(usize),
    ToggleMonth(usize),
    Pattern(PatternMode),
    Ordinal(Ordinal),
    NthTarget(NthTarget),
    Ends(Ends),
    /// The calendar system (CLDR name) a custom repeat counts in.
    Scale(String),
    Skip(SkipMode),
    ApplyCustom,
    /// Shows or hides a calendar's events (by href) in the Calendar view.
    ToggleCalendar(String),
    /// Lists only one address book's people in Contacts (source, href),
    /// or every book's.
    ContactsBook(Option<(String, String)>),
    /// Shows the planner (emails and tasks to block out time for) beside
    /// the grids, or hides it.
    Plan(bool),
    /// Blocks out focus time for these emails and tasks, one after
    /// another, from where they were dropped (`time_blocks.rs`).
    Block(
        Vec<super::time_blocks::BlockItem>,
        super::time_blocks::BlockAt,
    ),
    /// Opens what a focus block links to: its email or its task.
    OpenLinked(crate::manage::backend::scheduling::FocusLink),
    /// Shows the second time zone's chooser, or hides it.
    Zones(bool),
    /// Shows this second time zone beside the time grid's hours (an IANA
    /// name; `None`: the one typed), or none (`Some("")`).
    SecondZone(Option<String>),
}

/// The preference keeping the calendars hidden in the Calendar view (a
/// JSON list of hrefs).
pub(super) const HIDDEN_CALENDARS: &str = "calendars_hidden";

/// The preference keeping the Day view a column for each calendar ("1").
pub(super) const DAY_SPLIT: &str = "calendar_day_split";

/// Inputs to `custom_rule`, grouped so tests and UI build the exact same RRULE.
#[derive(Clone, Debug, Default)]
pub(super) struct CustomRuleSpec {
    pub freq: Freq,
    pub interval: u32,
    pub days: [bool; 7],
    pub months: [bool; 12],
    pub pattern: PatternMode,
    pub month_days: Vec<i32>,
    pub ordinal: Ordinal,
    pub nth_target: NthTarget,
    pub ends: Ends,
    pub count: u32,
    pub until: Option<NaiveDate>,
    /// RSCALE's calendar (CLDR name; empty for Gregorian), the months of
    /// it a yearly repeat is in (`(5, true)` is `5L`), and SKIP.
    pub scale: String,
    pub scale_months: Vec<(u8, bool)>,
    pub skip: SkipMode,
}

pub(super) struct CalViews {
    pub(super) view: CalendarView,
    /// The day the Day, Week and Month views show, or show around.
    pub(super) anchor: NaiveDate,
    /// The calendar's settings shown in place of the calendar.
    pub(super) manage: bool,
    pub(super) custom_open: bool,
    pub(super) freq: Freq,
    pub(super) interval: Entity<InputState>,
    pub(super) days: [bool; 7],
    pub(super) months: [bool; 12],
    pub(super) pattern: PatternMode,
    pub(super) month_day: Entity<InputState>,
    pub(super) ordinal: Ordinal,
    pub(super) nth_target: NthTarget,
    pub(super) ends: Ends,
    pub(super) count: Entity<InputState>,
    pub(super) until: Entity<InputState>,
    /// The calendar system (CLDR name) a monthly or yearly custom repeat
    /// counts in, its months by number where it's not Gregorian, and
    /// what a missing date becomes.
    pub(super) scale: String,
    pub(super) scale_months: Entity<InputState>,
    pub(super) skip: SkipMode,
    pub(super) scroll: ScrollHandle,
    /// Vertical scroll handle of the 24-hour Day/Week time grid.
    pub(super) grid_scroll: ScrollHandle,
    /// Whether the time grid has auto-scrolled to business hours yet.
    pub(super) grid_scrolled: bool,
    /// Calendars whose events the Calendar view leaves out (hrefs).
    pub(super) hidden: std::collections::BTreeSet<String>,
    /// The address book Contacts lists alone (source, href), if one.
    pub(super) contacts_book: Option<(String, String)>,
    /// Where the event dragged on the time grid would go.
    pub(super) drag: Option<GridDrag>,
    /// An event dropped elsewhere, until it is saved there.
    pub(super) moving: Option<Moving>,
    /// The Day view's events in a column for each calendar shown.
    pub(super) split: bool,
    /// The planner beside the grids, and what it lists (`time_blocks.rs`).
    pub(super) plan: bool,
    pub(super) planner: super::time_blocks::Planner,
    /// Where something dragged onto the time grid would be blocked out.
    pub(super) block_ghost: Option<super::time_blocks::BlockGhost>,
    /// Focus blocks dropped on the grid, shown until they're saved.
    pub(super) adding: Vec<crate::sync::ical::Event>,
    /// The second time zone shown beside the time grid's hours.
    pub(super) second_zone: Option<chrono_tz::Tz>,
    /// Its chooser is open, and what's typed in it.
    pub(super) zones_open: bool,
    pub(super) zone_input: Entity<InputState>,
    /// Whether a calendar takes focus blocks, as of a preferences revision
    /// (`MailApp::can_block_time`).
    pub(super) can_block: std::cell::Cell<Option<(u64, bool)>>,
}
impl CalViews {
    pub(super) fn new(window: &mut Window, cx: &mut App) -> Self {
        let today = Local::now().date_naive();
        let mut months = [false; 12];
        months[today.month0() as usize] = true;
        Self {
            view: CalendarView::default(),
            anchor: today,
            manage: false,
            custom_open: false,
            freq: Freq::default(),
            interval: input("1", false, window, cx),
            days: [false; 7],
            months,
            pattern: PatternMode::default(),
            month_day: input(t!("calendar-views-15-or-1-for-last-day"), false, window, cx),
            ordinal: Ordinal::default(),
            nth_target: NthTarget::from_chrono(today.weekday()),
            ends: Ends::default(),
            count: input("10", false, window, cx),
            until: input("2027-06-30", false, window, cx),
            scale: SCALES[0].to_owned(),
            scale_months: input(t!("calendar-views-month-numbers-hint"), false, window, cx),
            skip: SkipMode::default(),
            scroll: ScrollHandle::new(),
            grid_scroll: ScrollHandle::new(),
            grid_scrolled: false,
            hidden: Default::default(),
            contacts_book: None,
            drag: None,
            moving: None,
            split: false,
            plan: false,
            planner: Default::default(),
            block_ghost: None,
            adding: Vec::new(),
            second_zone: None,
            zones_open: false,
            zone_input: input(t!("calendar-views-second-zone-hint"), false, window, cx),
            can_block: Default::default(),
        }
    }

    /// The calendars hidden when Picacho was last open.
    pub(super) fn load_hidden(&mut self, store: &crate::manage::store::Store) {
        self.hidden = store
            .preference(HIDDEN_CALENDARS)
            .and_then(|j| serde_json::from_str(&j).ok())
            .unwrap_or_default();
        self.split = store.preference(DAY_SPLIT).is_some_and(|v| v == "1");
        self.plan = store
            .preference(super::time_blocks::PLAN_OPEN)
            .is_some_and(|v| v == "1");
        self.second_zone = store
            .preference(crate::manage::backend::scheduling::SECOND_ZONE)
            .and_then(|z| z.parse().ok());
    }
}

/// Colours for calendars that keep none, by their place in the list, after
/// the first's (`first_calendar_color`): distinct on light and dark
/// backgrounds alike.
const CALENDAR_PALETTE: [u32; 7] = [
    0x2e9d6a, 0xd9822b, 0x8b5cf6, 0xe0457b, 0x0ea5e9, 0x9a7b4f, 0x64748b,
];

/// The colour of the first calendar when it keeps none, and of events whose
/// calendar isn't known: blue, so a lone calendar isn't the accent's green
/// everywhere.
pub(super) fn first_calendar_color(c: Colors) -> u32 {
    Hue::Blue.solid(c)
}

/// `#RRGGBB` or `#RRGGBBAA` (the alpha left out) as a colour.
pub(super) fn parse_color(text: &str) -> Option<u32> {
    let hex = text.trim().strip_prefix('#')?;
    let rgb = hex.get(..6).filter(|_| hex.len() == 6 || hex.len() == 8)?;
    u32::from_str_radix(rgb, 16).ok()
}

impl MailApp {
    /// Each calendar's colour (by href): its own, else one of the palette's
    /// by its place, the first `first_calendar_color`.
    pub(super) fn calendar_colors(&self) -> HashMap<String, u32> {
        let c = self.colors();
        self.backend
            .calendar_list()
            .into_iter()
            .enumerate()
            .map(|(i, cal)| {
                let color = parse_color(&cal.color).unwrap_or(if i == 0 {
                    first_calendar_color(c)
                } else {
                    CALENDAR_PALETTE[(i - 1) % CALENDAR_PALETTE.len()]
                });
                (cal.href, color)
            })
            .collect()
    }

    /// A choice among calendars or address books: its name, a dot of its
    /// colour where it has one (hollow while `on` is false, for a calendar
    /// hidden), and `hint` (its account) spoken and shown on hover.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn choice_chip(
        &self,
        id: String,
        label: String,
        hint: String,
        dot: Option<u32>,
        on: bool,
        action: Action,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        let c = self.colors();
        let selector = id.clone();
        let spoken = if hint.is_empty() {
            label.clone()
        } else {
            format!("{label}, {hint}")
        };
        let tip: SharedString = hint.into();
        div()
            .id(SharedString::from(id))
            .debug_selector(move || selector)
            .role(Role::Button)
            .aria_label(spoken)
            .aria_selected(on)
            .focusable()
            .tab_stop(true)
            .focus_visible(move |s| s.border_2().border_color(rgb(c.accent)))
            .h(px(if self.mobile.on {
                super::mobile::TOUCH
            } else {
                28.
            }))
            .px_2p5()
            .flex()
            .items_center()
            .gap(px(6.))
            .rounded_full()
            .border_1()
            .cursor_pointer()
            .text_size(c.ts(12.))
            .when(on, |d| {
                d.border_color(rgb(if dot.is_some() { c.border } else { c.accent }))
                    .bg(rgb(if dot.is_some() { c.raised } else { c.soft }))
                    .text_color(rgb(c.text))
            })
            .when(!on, |d| {
                d.border_color(rgb(c.border)).text_color(rgb(c.muted))
            })
            .hover(move |s| s.bg(rgb(c.soft)))
            .when_some(dot, |d, color| {
                d.child(
                    div()
                        .size(px(9.))
                        .flex_shrink_0()
                        .rounded_full()
                        .border_2()
                        .border_color(rgb(color))
                        .when(on, |d| d.bg(rgb(color))),
                )
            })
            .child(div().max_w(px(200.)).truncate().child(label))
            .when(!tip.is_empty(), |d| {
                d.tooltip(move |w, cx| Tooltip::new(tip.clone()).build(w, cx))
            })
            .on_click(cx.listener(move |this, _, w, cx| this.handle(action.clone(), w, cx)))
    }

    /// The calendars the Day view shows a column each for, split: those
    /// with events shown (href, name). Fewer than two: it isn't split.
    pub(super) fn day_columns(&self) -> Vec<(String, String)> {
        self.backend
            .calendar_list()
            .into_iter()
            .filter(|cal| {
                cal.events && self.shows_calendar(&cal.href) && !self.cal.hidden.contains(&cal.href)
            })
            .map(|cal| (cal.href, cal.name))
            .collect()
    }

    /// The calendars whose events the view shows, each turned off and on
    /// by a press: shown where there's more than one.
    pub(super) fn calendar_filter_row(&self, cx: &Context<Self>) -> Option<AnyElement> {
        let cals: Vec<_> = self
            .backend
            .calendar_list()
            .into_iter()
            .filter(|cal| cal.events && self.shows_calendar(&cal.href))
            .collect();
        if cals.len() < 2 {
            return None;
        }
        let accounts = cals
            .iter()
            .map(|cal| cal.account.as_str())
            .collect::<std::collections::BTreeSet<_>>()
            .len();
        let colors = self.calendar_colors();
        let mut row = div()
            .id("calendar-filter")
            .debug_selector(|| "calendar-filter".into())
            .role(Role::Group)
            .aria_label(t!("calendar-views-calendars-shown"))
            .flex()
            .flex_wrap()
            .gap_2();
        for (i, cal) in cals.into_iter().enumerate() {
            let on = !self.cal.hidden.contains(&cal.href);
            row = row.child(self.choice_chip(
                format!("calendar-filter-{i}"),
                cal.name.clone(),
                if accounts > 1 {
                    cal.account.clone()
                } else {
                    String::new()
                },
                colors.get(&cal.href).copied(),
                on,
                Action::Calendar(CalAction::ToggleCalendar(cal.href.clone())),
                cx,
            ));
        }
        Some(row.into_any_element())
    }

    /// The event editor's choice of calendar: those it can be saved in,
    /// with the one it's in. `None` where there's only one.
    pub(super) fn event_calendar_choice(&self, cx: &Context<Self>) -> Option<AnyElement> {
        let chosen = &self.item_editors.event_calendar;
        let cals: Vec<_> = self
            .backend
            .calendar_list()
            .into_iter()
            .filter(|cal| (cal.events && cal.writable) || &cal.href == chosen)
            .collect();
        if cals.len() < 2 {
            return None;
        }
        let accounts = cals
            .iter()
            .map(|cal| cal.account.as_str())
            .collect::<std::collections::BTreeSet<_>>()
            .len();
        let colors = self.calendar_colors();
        let c = self.colors();
        let mut row = div()
            .id("event-calendar")
            .debug_selector(|| "event-calendar".into())
            .role(Role::RadioGroup)
            .aria_label(t!("calendar-views-calendar"))
            .flex()
            .flex_wrap()
            .gap_2();
        for (i, cal) in cals.into_iter().enumerate() {
            let on = &cal.href == chosen;
            row = row.child(
                self.choice_chip(
                    format!("event-calendar-{i}"),
                    cal.name.clone(),
                    if accounts > 1 {
                        cal.account.clone()
                    } else {
                        String::new()
                    },
                    colors.get(&cal.href).copied(),
                    true,
                    Action::Items(super::item_editors::ItemAction::EventCalendar(
                        cal.href.clone(),
                    )),
                    cx,
                )
                .when(on, |d| d.border_color(rgb(c.accent)).bg(rgb(c.soft))),
            );
        }
        Some(
            div()
                .flex()
                .flex_col()
                .gap_1()
                .child(
                    div()
                        .text_size(c.ts(12.))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(rgb(c.muted))
                        .child(t!("calendar-views-calendar")),
                )
                .child(row)
                .into_any_element(),
        )
    }

    /// Each event's colour (by uid): its calendar's.
    pub(super) fn event_colors(&self) -> HashMap<String, u32> {
        let colors = self.calendar_colors();
        self.backend
            .event_calendars()
            .into_iter()
            .filter_map(|(uid, href)| Some((uid, *colors.get(&href)?)))
            .collect()
    }
}

/// Parses a comma-separated list of month days (`1..=31` or `-31..=-1`).
fn parse_month_days(text: &str) -> Vec<i32> {
    let mut out = Vec::new();
    for part in text.split([',', ' ']) {
        let trimmed = part.trim();
        if trimmed.is_empty() {
            continue;
        }
        if let Ok(d) = trimmed.parse::<i32>()
            && ((-31..=-1).contains(&d) || (1..=31).contains(&d))
            && !out.contains(&d)
        {
            out.push(d);
        }
    }
    out
}

/// Month numbers of another calendar (`5, 5L`): `None` where one isn't.
fn parse_scale_months(text: &str) -> Option<Vec<(u8, bool)>> {
    let mut out = Vec::new();
    for part in text
        .split([',', ' '])
        .map(str::trim)
        .filter(|p| !p.is_empty())
    {
        let (n, leap) = match part.strip_suffix(['L', 'l']) {
            Some(n) => (n, true),
            None => (part, false),
        };
        let n: u8 = n.parse().ok().filter(|n| (1..=14).contains(n))?;
        if !out.contains(&(n, leap)) {
            out.push((n, leap));
        }
    }
    out.sort_unstable();
    Some(out)
}

/// An RRULE from the custom repeat form's choices.
pub(super) fn custom_rule(spec: &CustomRuleSpec) -> String {
    // Days and weeks are the same in every calendar: only months and
    // years are counted in another (RFC 7529), and only they lack dates.
    let by_months = matches!(spec.freq, Freq::Monthly | Freq::Yearly);
    let gregorian = !by_months || is_gregorian(&spec.scale);
    let skip = if by_months { spec.skip.key() } else { None };
    let mut rule = if !gregorian {
        format!(
            "RSCALE={};FREQ={}",
            spec.scale.to_ascii_uppercase(),
            spec.freq.key()
        )
    } else if skip.is_some() {
        format!("RSCALE=GREGORIAN;FREQ={}", spec.freq.key())
    } else {
        format!("FREQ={}", spec.freq.key())
    };
    if spec.interval > 1 {
        rule.push_str(&format!(";INTERVAL={}", spec.interval));
    }
    match spec.freq {
        Freq::Daily => {}
        Freq::Weekly => {
            let byday: Vec<&str> = weekday_names()
                .iter()
                .zip(&spec.days)
                .filter(|(_, on)| **on)
                .map(|((k, _), _)| *k)
                .collect();
            if !byday.is_empty() {
                rule.push_str(&format!(";BYDAY={}", byday.join(",")));
            }
        }
        Freq::Monthly => match spec.pattern {
            PatternMode::OnDayOfMonth => {
                if !spec.month_days.is_empty() {
                    let s: Vec<String> = spec.month_days.iter().map(i32::to_string).collect();
                    rule.push_str(&format!(";BYMONTHDAY={}", s.join(",")));
                }
            }
            PatternMode::OnNthWeekday => {
                let pos = spec.ordinal.pos();
                match spec.nth_target {
                    NthTarget::Day => rule.push_str(&format!(";BYMONTHDAY={pos}")),
                    NthTarget::Weekday => {
                        rule.push_str(&format!(";BYDAY=MO,TU,WE,TH,FR;BYSETPOS={pos}"))
                    }
                    NthTarget::Weekend => rule.push_str(&format!(";BYDAY=SA,SU;BYSETPOS={pos}")),
                    other => {
                        if let Some(code) = other.weekday_code() {
                            rule.push_str(&format!(";BYDAY={pos}{code}"));
                        }
                    }
                }
            }
        },
        Freq::Yearly => {
            let bymonth: Vec<String> = if gregorian {
                spec.months
                    .iter()
                    .enumerate()
                    .filter(|(_, on)| **on)
                    .map(|(i, _)| (i + 1).to_string())
                    .collect()
            } else {
                spec.scale_months
                    .iter()
                    .map(|(n, leap)| format!("{n}{}", if *leap { "L" } else { "" }))
                    .collect()
            };
            if !bymonth.is_empty() {
                rule.push_str(&format!(";BYMONTH={}", bymonth.join(",")));
            }
            match spec.pattern {
                PatternMode::OnDayOfMonth => {
                    if !spec.month_days.is_empty() {
                        let s: Vec<String> = spec.month_days.iter().map(i32::to_string).collect();
                        rule.push_str(&format!(";BYMONTHDAY={}", s.join(",")));
                    }
                }
                PatternMode::OnNthWeekday => {
                    let pos = spec.ordinal.pos();
                    match spec.nth_target {
                        NthTarget::Day => rule.push_str(&format!(";BYMONTHDAY={pos}")),
                        NthTarget::Weekday => {
                            rule.push_str(&format!(";BYDAY=MO,TU,WE,TH,FR;BYSETPOS={pos}"))
                        }
                        NthTarget::Weekend => {
                            rule.push_str(&format!(";BYDAY=SA,SU;BYSETPOS={pos}"))
                        }
                        other => {
                            if let Some(code) = other.weekday_code() {
                                rule.push_str(&format!(";BYDAY={pos}{code}"));
                            }
                        }
                    }
                }
            }
        }
    }
    if let Some(skip) = skip {
        rule.push_str(&format!(";SKIP={skip}"));
    }
    match spec.ends {
        Ends::After if spec.count > 0 => rule.push_str(&format!(";COUNT={}", spec.count)),
        Ends::On => {
            if let Some(d) = spec.until {
                rule.push_str(&format!(";UNTIL={}T235959Z", d.format("%Y%m%d")));
            }
        }
        _ => {}
    }
    rule
}

/// Local midnight of `day`, in Unix seconds.
pub(super) fn day_start(day: NaiveDate) -> i64 {
    Local
        .from_local_datetime(&day.and_hms_opt(0, 0, 0).unwrap_or_default())
        .earliest()
        .map(|t| t.timestamp())
        .unwrap_or(0)
}

/// Whether `e` falls on `day` (local time; all-day events by their date).
pub(super) fn on_day(e: &crate::sync::ical::Event, day: NaiveDate) -> bool {
    if e.all_day {
        let start = chrono::DateTime::from_timestamp(e.start, 0).map(|t| t.date_naive());
        let end =
            chrono::DateTime::from_timestamp(e.end.max(e.start + 1) - 1, 0).map(|t| t.date_naive());
        return matches!((start, end), (Some(s), Some(t)) if s <= day && day <= t);
    }
    let (from, to) = (day_start(day), day_start(day + Days::days(1)));
    e.start < to && e.end.max(e.start + 1) > from
}

pub(super) fn time_of(ts: i64) -> String {
    Local
        .timestamp_opt(ts, 0)
        .single()
        .map(|t| t.local(t!("dates-calendar-time")))
        .unwrap_or_default()
}

/// A timed event laid out on a single day's 24-hour column, with overlap
/// columns assigned so concurrent events sit cleanly side-by-side.
#[derive(Clone, Debug)]
struct PlacedEvent<'a> {
    event: &'a crate::sync::ical::Event,
    /// Visual top offset in pixels from midnight (`0.0..=24.0 * HOUR_HEIGHT`).
    top: f32,
    /// Visual height in pixels (at least `MIN_EVENT_HEIGHT`).
    height: f32,
    /// Zero-based horizontal slot inside its overlap cluster.
    col: usize,
    /// Number of horizontal slots in its overlap cluster (`>= 1`).
    cols: usize,
}

/// Where the band of `e`'s travel time goes in `day`'s column, its event
/// placed at `top`: (top, height, minutes); `None` where it has none.
fn travel_band(e: &crate::sync::ical::Event, day: NaiveDate, top: f32) -> Option<(f32, f32, i64)> {
    let travel = e.travel_time()?;
    let from = day_start(day);
    let span = (day_start(day + Days::days(1)) - from).max(1) as f32;
    let height = (travel as f32 / span) * (24. * HOUR_HEIGHT);
    let band_top = (top - height).max(0.);
    let height = top - band_top;
    (height >= 2.).then_some((band_top, height, (travel + 59) / 60))
}

/// Computes non-overlapping vertical & horizontal geometry for all timed
/// events occurring on `day`.
fn layout_day_events<'a>(
    events: &[&'a crate::sync::ical::Event],
    day: NaiveDate,
) -> Vec<PlacedEvent<'a>> {
    let from = day_start(day);
    let to = day_start(day + Days::days(1));
    let span = (to - from).max(1) as f32;
    let day_px = 24. * HOUR_HEIGHT;

    let mut items: Vec<(&'a crate::sync::ical::Event, f32, f32)> = events
        .iter()
        .filter(|e| !e.all_day)
        .filter_map(|&e| {
            let s = e.start.max(from);
            let t = e.end.max(e.start + 1).min(to);
            if t <= from || s >= to {
                return None;
            }
            let top = ((s - from) as f32 / span) * day_px;
            let raw_h = ((t - s) as f32 / span) * day_px;
            let height = raw_h
                .max(MIN_EVENT_HEIGHT)
                .min((day_px - top).max(MIN_EVENT_HEIGHT));
            Some((e, top, top + height))
        })
        .collect();

    // Earliest start first; longer events first on ties.
    items.sort_by(|a, b| {
        a.1.total_cmp(&b.1)
            .then_with(|| (b.2 - b.1).total_cmp(&(a.2 - a.1)))
    });

    // Partition into overlap clusters: each cluster shares a consistent column count.
    let mut out = Vec::with_capacity(items.len());
    let mut i = 0;
    while i < items.len() {
        let mut cluster_end = items[i].2;
        let mut j = i + 1;
        while j < items.len() && items[j].1 < cluster_end - 0.5 {
            cluster_end = cluster_end.max(items[j].2);
            j += 1;
        }
        // Greedy interval-graph coloring within items[i..j].
        let mut col_ends: Vec<f32> = Vec::new();
        let mut assigned: Vec<(usize, usize)> = Vec::with_capacity(j - i);
        for (idx, &(_, start, end)) in items[i..j].iter().enumerate() {
            let slot = col_ends
                .iter()
                .position(|&e| e <= start + 0.5)
                .unwrap_or_else(|| {
                    col_ends.push(0.);
                    col_ends.len() - 1
                });
            col_ends[slot] = end;
            assigned.push((i + idx, slot));
        }
        let cols = col_ends.len().max(1);
        for (item_idx, col) in assigned {
            let (event, top, bottom) = items[item_idx];
            out.push(PlacedEvent {
                event,
                top,
                height: (bottom - top).max(MIN_EVENT_HEIGHT),
                col,
                cols,
            });
        }
        i = j;
    }
    out
}

impl MailApp {
    /// Pre-fills the custom repeat editor from the event's current repeat rule
    /// (if any) and start date.
    fn populate_custom_repeat(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        use crate::sync::ical::Rule;
        let rule_str = match &self.event_repeat {
            calendar::Repeat::Never => String::new(),
            calendar::Repeat::Daily => "FREQ=DAILY".into(),
            calendar::Repeat::Weekly => "FREQ=WEEKLY".into(),
            calendar::Repeat::Monthly => "FREQ=MONTHLY".into(),
            calendar::Repeat::Yearly => "FREQ=YEARLY".into(),
            calendar::Repeat::Kept(r) => r.clone(),
        };
        // Reset to sensible defaults derived from the event's start date (or today).
        let start_date = self
            .read_when(&Self::value(&self.event_start, cx))
            .and_then(|(ts, all_day, _)| {
                // A date is kept as its midnight in UTC.
                if all_day {
                    chrono::DateTime::from_timestamp(ts, 0).map(|t| t.date_naive())
                } else {
                    Local.timestamp_opt(ts, 0).single().map(|t| t.date_naive())
                }
            })
            .unwrap_or_else(|| Local::now().date_naive());
        self.cal.days = [false; 7];
        self.cal.months = [false; 12];
        self.cal.months[start_date.month0() as usize] = true;
        self.cal.pattern = PatternMode::OnDayOfMonth;
        self.cal.ordinal =
            Ordinal::from_pos(((start_date.day() - 1) / 7 + 1) as i32).unwrap_or(Ordinal::Last);
        self.cal.nth_target = NthTarget::from_chrono(start_date.weekday());
        self.cal.ends = Ends::Never;
        self.cal.scale = SCALES[0].to_owned();
        self.cal.skip = SkipMode::Omit;
        Self::set(&self.cal.interval, "1", w, cx);
        Self::set(&self.cal.month_day, start_date.day().to_string(), w, cx);
        Self::set(&self.cal.scale_months, "", w, cx);

        let Some(parsed) = Rule::parse(&rule_str) else {
            self.cal.days[start_date.weekday().num_days_from_monday() as usize] = true;
            return;
        };
        self.cal.freq = match parsed.freq.as_str() {
            "DAILY" => Freq::Daily,
            "WEEKLY" => Freq::Weekly,
            "MONTHLY" => Freq::Monthly,
            "YEARLY" => Freq::Yearly,
            _ => Freq::Weekly,
        };
        Self::set(&self.cal.interval, parsed.interval.to_string(), w, cx);
        if !is_gregorian(&parsed.rscale) {
            self.cal.scale = parsed.rscale.to_ascii_lowercase();
            let mut months: Vec<(u32, bool)> = parsed
                .by_month
                .iter()
                .map(|m| (*m, false))
                .chain(parsed.leap_months.iter().map(|m| (*m, true)))
                .collect();
            months.sort_unstable();
            let text = months
                .iter()
                .map(|(m, leap)| format!("{m}{}", if *leap { "L" } else { "" }))
                .collect::<Vec<_>>()
                .join(", ");
            Self::set(&self.cal.scale_months, &text, w, cx);
        }
        self.cal.skip = SkipMode::of(&parsed.skip);

        if !parsed.by_month.is_empty() && is_gregorian(&parsed.rscale) {
            self.cal.months = [false; 12];
            for m in &parsed.by_month {
                if (1..=12).contains(m) {
                    self.cal.months[(m - 1) as usize] = true;
                }
            }
        }
        if !parsed.by_month_day.is_empty() {
            self.cal.pattern = PatternMode::OnDayOfMonth;
            let text = parsed
                .by_month_day
                .iter()
                .map(i32::to_string)
                .collect::<Vec<_>>()
                .join(", ");
            Self::set(&self.cal.month_day, &text, w, cx);
        }
        if !parsed.by_day.is_empty() {
            if self.cal.freq == Freq::Weekly {
                for (_, wd) in &parsed.by_day {
                    self.cal.days[wd.num_days_from_monday() as usize] = true;
                }
            } else {
                self.cal.pattern = PatternMode::OnNthWeekday;
                let weekdays_only = parsed.by_day.len() == 5
                    && parsed.by_day.iter().all(|(n, d)| {
                        *n == 0
                            && matches!(
                                d,
                                chrono::Weekday::Mon
                                    | chrono::Weekday::Tue
                                    | chrono::Weekday::Wed
                                    | chrono::Weekday::Thu
                                    | chrono::Weekday::Fri
                            )
                    });
                let weekend_only = parsed.by_day.len() == 2
                    && parsed.by_day.iter().all(|(n, d)| {
                        *n == 0 && matches!(d, chrono::Weekday::Sat | chrono::Weekday::Sun)
                    });
                if let Some(&pos) = parsed.by_set_pos.first() {
                    if let Some(ord) = Ordinal::from_pos(pos) {
                        self.cal.ordinal = ord;
                    }
                    if weekdays_only {
                        self.cal.nth_target = NthTarget::Weekday;
                    } else if weekend_only {
                        self.cal.nth_target = NthTarget::Weekend;
                    }
                } else if let Some(&(n, wd)) = parsed.by_day.first() {
                    if let Some(ord) = Ordinal::from_pos(n) {
                        self.cal.ordinal = ord;
                    }
                    self.cal.nth_target = NthTarget::from_chrono(wd);
                }
            }
        } else if self.cal.freq == Freq::Weekly {
            self.cal.days[start_date.weekday().num_days_from_monday() as usize] = true;
        }
        if let Some(c) = parsed.count {
            self.cal.ends = Ends::After;
            Self::set(&self.cal.count, c.to_string(), w, cx);
        } else if let Some(u) = parsed.until {
            self.cal.ends = Ends::On;
            let d = chrono::DateTime::from_timestamp(u, 0)
                .map(|t| t.format("%Y-%m-%d").to_string())
                .unwrap_or_default();
            Self::set(&self.cal.until, &d, w, cx);
        }
    }

    pub(super) fn cal_action(&mut self, action: CalAction, w: &mut Window, cx: &mut Context<Self>) {
        let step = |view: CalendarView, d: NaiveDate, by: i64| match view {
            CalendarView::Day | CalendarView::Agenda => d + Days::days(by),
            CalendarView::Week | CalendarView::MultiWeek => d + Days::days(7 * by),
            CalendarView::Month => {
                let months = d.year() * 12 + d.month0() as i32 + by as i32;
                NaiveDate::from_ymd_opt(months.div_euclid(12), months.rem_euclid(12) as u32 + 1, 1)
                    .unwrap_or(d)
            }
            CalendarView::Year => {
                NaiveDate::from_ymd_opt(d.year() + by as i32, d.month(), 1).unwrap_or(d)
            }
        };
        match action {
            CalAction::Open(view) => {
                if view != AppView::LocalFolders {
                    self.leave_local_folders(cx);
                }
                if view != AppView::Contacts {
                    self.forget_contact_photos();
                }
                if view != AppView::Attachments {
                    self.leave_library();
                }
                self.app_view = Some(view);
                self.cal.manage = false;
                self.leave_summary();
                self.subs_open = false;
                self.modal = None;
                if view == AppView::Calendar && self.backend.calendar_server().is_some() {
                    self.handle(Action::SyncCalendar, w, cx);
                }
                if view == AppView::Calendar && self.cal.plan {
                    self.load_planner(cx);
                }
                if view == AppView::Tasks {
                    self.sync_tasks_quietly(cx);
                }
                if view == AppView::Notes {
                    self.sync_notes_quietly(cx);
                }
                if view == AppView::Attachments {
                    self.load_library(cx);
                }
                if view == AppView::LocalFolders {
                    self.load_local(cx);
                }
                if view == AppView::Search {
                    self.everywhere.input.update(cx, |s, cx| s.focus(w, cx));
                }
            }
            CalAction::Close => {
                self.leave_local_folders(cx);
                self.forget_contact_photos();
                self.leave_library();
                self.app_view = None;
                self.cal.manage = false;
            }
            CalAction::Manage(on) => {
                self.cal.manage = on;
                if on {
                    self.load_meetings(cx);
                }
            }
            CalAction::Split(on) => {
                self.cal.split = on;
                self.backend
                    .store
                    .set_preference_soon(DAY_SPLIT, if on { "1" } else { "" });
            }
            CalAction::ToggleCalendar(href) => {
                if !self.cal.hidden.remove(&href) {
                    self.cal.hidden.insert(href);
                }
                if let Ok(json) = serde_json::to_string(&self.cal.hidden) {
                    self.backend
                        .store
                        .set_preference_soon(HIDDEN_CALENDARS, &json);
                }
            }
            CalAction::ContactsBook(book) => self.cal.contacts_book = book,
            CalAction::Plan(on) => self.set_plan(on, cx),
            CalAction::Block(items, at) => self.block_time(items, at, cx),
            CalAction::OpenLinked(link) => self.open_linked(link, w, cx),
            CalAction::Zones(open) => {
                self.cal.zones_open = open;
                if open {
                    self.cal.zone_input.read(cx).focus_handle(cx).focus(w, cx);
                }
            }
            CalAction::SecondZone(zone) => self.set_second_zone(zone, w, cx),
            CalAction::View(v) => {
                if matches!(v, CalendarView::Day | CalendarView::Week) && !self.cal.grid_scrolled {
                    self.cal.grid_scrolled = true;
                    self.cal
                        .grid_scroll
                        .set_offset(point(px(0.), px(-7. * HOUR_HEIGHT)));
                }
                self.cal.view = v;
            }
            CalAction::Previous => self.cal.anchor = step(self.cal.view, self.cal.anchor, -1),
            CalAction::Next => self.cal.anchor = step(self.cal.view, self.cal.anchor, 1),
            CalAction::Today => self.cal.anchor = Local::now().date_naive(),
            CalAction::OpenDay(d) => {
                self.cal.anchor = d;
                if !self.cal.grid_scrolled {
                    self.cal.grid_scrolled = true;
                    self.cal
                        .grid_scroll
                        .set_offset(point(px(0.), px(-7. * HOUR_HEIGHT)));
                }
                self.cal.view = CalendarView::Day;
            }
            CalAction::OpenMonth(d) => {
                self.cal.anchor = d;
                self.cal.view = CalendarView::Month;
            }
            CalAction::Print => self.print_calendar(w, cx),
            CalAction::MoveEvent {
                uid,
                occurrence,
                start,
                end,
            } => self.move_event(uid, occurrence, start, end, cx),
            CalAction::Custom(open) => {
                if open && !self.cal.custom_open {
                    self.populate_custom_repeat(w, cx);
                }
                self.cal.custom_open = open;
            }
            CalAction::Freq(f) => self.cal.freq = f,
            CalAction::ToggleDay(i) => {
                if let Some(d) = self.cal.days.get_mut(i) {
                    *d = !*d;
                }
            }
            CalAction::ToggleMonth(i) => {
                if let Some(m) = self.cal.months.get_mut(i) {
                    *m = !*m;
                }
            }
            CalAction::Pattern(p) => self.cal.pattern = p,
            CalAction::Ordinal(o) => self.cal.ordinal = o,
            CalAction::NthTarget(t) => self.cal.nth_target = t,
            CalAction::Ends(e) => self.cal.ends = e,
            CalAction::Scale(scale) => self.cal.scale = scale,
            CalAction::Skip(skip) => self.cal.skip = skip,
            CalAction::ApplyCustom => {
                let interval = Self::value(&self.cal.interval, cx)
                    .trim()
                    .parse::<u32>()
                    .unwrap_or(1)
                    .clamp(1, 999);
                let count = Self::value(&self.cal.count, cx)
                    .trim()
                    .parse::<u32>()
                    .unwrap_or(0);
                // 2027-06-30, or words with Understand dates ("end of june").
                let until = self.read_day(&Self::value(&self.cal.until, cx));
                if self.cal.ends == Ends::After && count == 0 {
                    self.notice(t!("calendar-views-say-how-many-times-it-repeats"), true, cx);
                    return;
                }
                if self.cal.ends == Ends::On && until.is_none() {
                    self.notice(t!("calendar-views-type-the-last-date-as-2027"), true, cx);
                    return;
                }
                let md_raw = Self::value(&self.cal.month_day, cx);
                let month_days = parse_month_days(&md_raw);
                if matches!(self.cal.freq, Freq::Monthly | Freq::Yearly)
                    && self.cal.pattern == PatternMode::OnDayOfMonth
                    && !md_raw.trim().is_empty()
                    && month_days.is_empty()
                {
                    self.notice(t!("calendar-views-type-day-numbers-from-1-to"), true, cx);
                    return;
                }
                let scale_months =
                    if self.cal.freq == Freq::Yearly && !is_gregorian(&self.cal.scale) {
                        match parse_scale_months(&Self::value(&self.cal.scale_months, cx)) {
                            Some(months) => months,
                            None => {
                                self.notice(t!("calendar-views-type-month-numbers"), true, cx);
                                return;
                            }
                        }
                    } else {
                        Vec::new()
                    };
                let spec = CustomRuleSpec {
                    freq: self.cal.freq,
                    interval,
                    days: self.cal.days,
                    months: self.cal.months,
                    pattern: self.cal.pattern,
                    month_days,
                    ordinal: self.cal.ordinal,
                    nth_target: self.cal.nth_target,
                    ends: self.cal.ends,
                    count,
                    until,
                    scale: self.cal.scale.clone(),
                    scale_months,
                    skip: self.cal.skip,
                };
                let rule = custom_rule(&spec);
                self.handle(Action::EventRepeat(calendar::Repeat::of(&rule)), w, cx);
                self.cal.custom_open = false;
            }
        }
        cx.notify();
    }

    /// The custom repeat form, under the event editor's Repeats choices.
    pub(super) fn custom_repeat_form(&self, cx: &Context<Self>) -> AnyElement {
        let c = self.colors();
        let act = |a: CalAction| Action::Calendar(a);
        let small = |t: &str| {
            div()
                .text_size(c.ts(12.))
                .font_weight(FontWeight::MEDIUM)
                .text_color(rgb(c.muted))
                .child(t.to_owned())
        };
        if !self.cal.custom_open {
            return div()
                .child(self.link(
                    "custom-repeat",
                    t!("calendar-views-custom-repeat"),
                    act(CalAction::Custom(true)),
                    cx,
                ))
                .into_any_element();
        }
        let pill = |id: String, label: SharedString, on: bool, action: CalAction| {
            div()
                .id(SharedString::from(id))
                .px_2()
                .h(px(28.))
                .flex()
                .items_center()
                .rounded(px(radius_sm()))
                .cursor_pointer()
                .text_size(c.ts(12.))
                .border_1()
                .border_color(rgb(if on { c.accent } else { c.border }))
                .bg(rgb(if on { c.accent } else { c.surface }))
                .text_color(rgb(if on { c.on_accent } else { c.text }))
                .child(label)
                .on_click(cx.listener(move |this, _, w, cx| {
                    this.handle(Action::Calendar(action.clone()), w, cx)
                }))
        };
        let freqs = self.segmented(
            "custom-freq",
            [Freq::Daily, Freq::Weekly, Freq::Monthly, Freq::Yearly]
                .into_iter()
                .map(|f| {
                    let label = match f {
                        Freq::Daily => t!("calendar-views-daily"),
                        Freq::Weekly => t!("calendar-views-weekly"),
                        Freq::Monthly => t!("calendar-views-monthly"),
                        Freq::Yearly => t!("calendar-views-yearly"),
                    };
                    (
                        label.to_owned(),
                        act(CalAction::Freq(f)),
                        self.cal.freq == f,
                    )
                })
                .collect(),
            cx,
        );
        let mut days = div().flex().flex_wrap().gap_1();
        for (i, (_, label)) in weekday_names().into_iter().enumerate() {
            days = days.child(pill(
                format!("custom-day-{i}"),
                label.into(),
                self.cal.days[i],
                CalAction::ToggleDay(i),
            ));
        }
        let mut months = div().flex().flex_wrap().gap_1();
        for (i, label) in month_names().into_iter().enumerate() {
            months = months.child(pill(
                format!("custom-month-{i}"),
                label.into(),
                self.cal.months[i],
                CalAction::ToggleMonth(i),
            ));
        }
        let pattern = self.segmented(
            "custom-pattern",
            vec![
                (
                    t!("calendar-views-on-day-of-month").into(),
                    act(CalAction::Pattern(PatternMode::OnDayOfMonth)),
                    self.cal.pattern == PatternMode::OnDayOfMonth,
                ),
                (
                    t!("calendar-views-on-the-nth-weekday").into(),
                    act(CalAction::Pattern(PatternMode::OnNthWeekday)),
                    self.cal.pattern == PatternMode::OnNthWeekday,
                ),
            ],
            cx,
        );
        let mut ordinals = div().flex().flex_wrap().gap_1();
        for ord in Ordinal::ALL {
            ordinals = ordinals.child(pill(
                format!("custom-ord-{}", ord.pos()),
                ord.label().into(),
                self.cal.ordinal == ord,
                CalAction::Ordinal(ord),
            ));
        }
        let mut targets = div().flex().flex_wrap().gap_1();
        for (i, target) in NthTarget::ALL.into_iter().enumerate() {
            targets = targets.child(pill(
                format!("custom-target-{i}"),
                target.label().into(),
                self.cal.nth_target == target,
                CalAction::NthTarget(target),
            ));
        }
        let ends = self.segmented(
            "custom-ends",
            vec![
                (
                    t!("calendar-views-never").into(),
                    act(CalAction::Ends(Ends::Never)),
                    self.cal.ends == Ends::Never,
                ),
                (
                    t!("calendar-views-after-a-number-of-times").into(),
                    act(CalAction::Ends(Ends::After)),
                    self.cal.ends == Ends::After,
                ),
                (
                    t!("calendar-views-on-a-date").into(),
                    act(CalAction::Ends(Ends::On)),
                    self.cal.ends == Ends::On,
                ),
            ],
            cx,
        );
        let monthly_or_yearly = matches!(self.cal.freq, Freq::Monthly | Freq::Yearly);
        let gregorian = is_gregorian(&self.cal.scale);
        let mut scales = div().flex().flex_wrap().gap_1();
        let mut offered: Vec<String> = SCALES.iter().map(|s| (*s).to_owned()).collect();
        // A rule made elsewhere in a calendar not offered keeps it.
        if !offered.contains(&self.cal.scale) {
            offered.push(self.cal.scale.clone());
        }
        for (i, scale) in offered.into_iter().enumerate() {
            scales = scales.child(pill(
                format!("custom-scale-{i}"),
                t!("calendar-views-calendar-name", calendar = scale.as_str()).into(),
                self.cal.scale == scale,
                CalAction::Scale(scale),
            ));
        }
        let skip = self.segmented(
            "custom-skip",
            [
                (t!("calendar-views-skip-it"), SkipMode::Omit),
                (t!("calendar-views-day-before"), SkipMode::Backward),
                (t!("calendar-views-day-after"), SkipMode::Forward),
            ]
            .into_iter()
            .map(|(label, mode)| {
                (
                    label.to_owned(),
                    act(CalAction::Skip(mode)),
                    self.cal.skip == mode,
                )
            })
            .collect(),
            cx,
        );
        div()
            .id("custom-repeat-form")
            .p_3()
            .rounded(px(radius_sm()))
            .border_1()
            .border_color(rgb(c.border))
            .flex()
            .flex_col()
            .gap_2()
            .child(small(t!("calendar-views-repeats")))
            .child(freqs)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(small(t!("calendar-views-every")))
                    .child(
                        div()
                            .w(px(70.))
                            .child(field(Input::new(&self.cal.interval), c, false)),
                    )
                    .child(small(self.cal.freq.unit())),
            )
            .when(self.cal.freq == Freq::Weekly, |d| {
                d.child(small(t!("calendar-views-on"))).child(days)
            })
            .when(monthly_or_yearly, |d| {
                d.child(small(t!("calendar-views-calendar-system")))
                    .child(scales)
            })
            .when(self.cal.freq == Freq::Yearly && gregorian, |d| {
                d.child(small(t!("calendar-views-in"))).child(months)
            })
            .when(self.cal.freq == Freq::Yearly && !gregorian, |d| {
                d.child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(small(t!("calendar-views-in")))
                        .child(div().w(px(190.)).child(field(
                            Input::new(&self.cal.scale_months),
                            c,
                            false,
                        ))),
                )
            })
            .when(monthly_or_yearly, |d| {
                d.child(pattern)
                    .when(self.cal.pattern == PatternMode::OnDayOfMonth, |d| {
                        d.child(
                            div()
                                .flex()
                                .items_center()
                                .gap_2()
                                .child(small(t!("calendar-views-day-s")))
                                .child(div().w(px(190.)).child(field(
                                    Input::new(&self.cal.month_day),
                                    c,
                                    false,
                                ))),
                        )
                    })
                    .when(self.cal.pattern == PatternMode::OnNthWeekday, |d| {
                        d.child(ordinals).child(targets)
                    })
                    .child(small(t!("calendar-views-when-the-date-doesnt-exist")))
                    .child(skip)
            })
            .child(small(t!("calendar-views-ends")))
            .child(ends)
            .when(self.cal.ends == Ends::After, |d| {
                d.child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(
                            div()
                                .w(px(70.))
                                .child(field(Input::new(&self.cal.count), c, false)),
                        )
                        .child(small("times")),
                )
            })
            .when(self.cal.ends == Ends::On, |d| {
                d.child(
                    div()
                        .w(px(160.))
                        .child(field(Input::new(&self.cal.until), c, false)),
                )
            })
            .child(
                div()
                    .flex()
                    .gap_2()
                    .child(self.button(
                        "custom-apply",
                        t!("calendar-views-use-this-repeat"),
                        "check",
                        act(CalAction::ApplyCustom),
                        true,
                        cx,
                    ))
                    .child(self.button(
                        "custom-cancel",
                        t!("calendar-views-cancel"),
                        "",
                        act(CalAction::Custom(false)),
                        false,
                        cx,
                    )),
            )
            .into_any_element()
    }

    /// The view switcher and, outside the agenda, the grid it shows.
    pub(super) fn calendar_grid(&self, cx: &Context<Self>) -> Option<AnyElement> {
        let c = self.colors();
        let view = self.cal.view;
        // The agenda is a list of its own (`calendar_agenda`).
        if view == CalendarView::Agenda {
            return None;
        }
        if view == CalendarView::Year {
            return Some(self.year_grid(cx));
        }
        let anchor = self.cal.anchor;
        let (from, days) = period(view, anchor);
        let mut events = self.workspace_agenda(
            day_start(from) - 86_400,
            day_start(from + Days::days(days as i64)) + 86_400,
        );
        // One dropped elsewhere shows there while it is saved.
        if let Some(m) = &self.cal.moving {
            for e in events
                .iter_mut()
                .filter(|e| e.uid == m.uid && e.recurrence_id == m.occurrence)
            {
                e.start = m.start;
                e.end = m.end;
            }
        }
        // Focus blocks dropped on the grid show there while they're saved.
        events.extend(self.cal.adding.iter().cloned());
        // Each in its calendar's colour.
        let event_colors = self.event_colors();
        let color_of = |e: &crate::sync::ical::Event| {
            event_colors
                .get(&e.uid)
                .copied()
                .unwrap_or(first_calendar_color(c))
        };
        // What can be dragged elsewhere: with a mouse, events of calendars
        // that can be written to, other than invitations from others.
        let phone = self.mobile.on;
        let compact = self.calendar_compact();
        let writable: HashSet<String> = self
            .backend
            .calendar_list()
            .into_iter()
            .filter(|cal| cal.writable)
            .map(|cal| cal.href)
            .collect();
        let calendar_of = self.backend.event_calendars();
        let movable = |e: &crate::sync::ical::Event| {
            !phone
                && !e.cancelled
                && calendar_of
                    .get(&e.uid)
                    .is_some_and(|href| writable.contains(href))
                && (e.organizer.is_none() || self.organizer_account(e).is_some())
        };
        let drag_of = |e: &crate::sync::ical::Event, from_day: NaiveDate, resize: bool| EventDrag {
            key: DRAG_KEYS.fetch_add(1, std::sync::atomic::Ordering::Relaxed),
            uid: e.uid.clone(),
            occurrence: e.recurrence_id,
            start: e.start,
            end: e.end.max(e.start),
            all_day: e.all_day,
            resize,
            from_day,
            top: e.start.max(day_start(from_day)),
            grab: Rc::new(std::cell::Cell::new(0.)),
            label: e.summary.clone(),
        };
        // The pointer's preview: a chip between days, nothing on the time
        // grid (where the event's new place shows instead).
        let preview = move |shown: bool| {
            move |d: &EventDrag, offset: Point<Pixels>, _: &mut Window, cx: &mut App| {
                d.grab.set(f32::from(offset.y));
                cx.new(|_| EventDragPreview {
                    label: d.label.clone().into(),
                    c,
                    offset,
                    shown,
                })
            }
        };
        let dragging = cx.has_active_drag();
        let grid_drag = self.cal.drag.as_ref().filter(|_| dragging);
        let now = Local::now();
        let today = now.date_naive();
        let now_y = (now.hour() as f32 + now.minute() as f32 / 60.) * HOUR_HEIGHT;
        let chip = |e: &crate::sync::ical::Event, i: String, day: NaiveDate| {
            let color = color_of(e);
            let uid = e.uid.clone();
            let occurrence = e.recurrence_id;
            let label = if e.all_day {
                e.summary.clone()
            } else {
                format!("{} {}", time_of(e.start), e.summary)
            };
            let chip = div()
                .id(SharedString::from(i))
                .px_1()
                .rounded(px(radius_xs()))
                .bg(rgb(c.soft))
                .border_l_2()
                .border_color(rgb(color))
                .text_size(c.ts(11.))
                .truncate()
                .cursor_pointer()
                .hover(move |s| s.bg(rgb(c.border)))
                .child(label)
                .on_click(cx.listener(move |this, _, w, cx| {
                    this.handle(Action::EditEvent(uid.clone(), occurrence), w, cx)
                }));
            if movable(e) {
                chip.on_drag(drag_of(e, day, false), preview(true))
            } else {
                chip
            }
        };
        // A day's cell takes an event dropped on it, moved by as many days,
        // and an email or task, blocking out time for it that day.
        let day_target = |cell: Stateful<Div>, day: NaiveDate| {
            if phone {
                return cell;
            }
            let cell = cell
                .drag_over::<EventDrag>(move |s, _, _, _| s.bg(rgb(c.soft)))
                .on_drop(
                    cx.listener(move |this, d: &EventDrag, w, cx| this.drop_on_day(d, day, w, cx)),
                );
            self.block_day_target(cell, day, cx)
        };
        let grid = match view {
            CalendarView::Month | CalendarView::MultiWeek => {
                let month = view == CalendarView::Month;
                let (cell_h, shown) = if month { (96., 3) } else { (124., 4) };
                let mut grid = div()
                    .flex()
                    .flex_col()
                    .border_1()
                    .border_color(rgb(c.border))
                    .rounded(px(radius_sm()))
                    .overflow_hidden();
                let mut names = div().flex().bg(rgb(c.bg));
                for (_, n) in weekday_names() {
                    names = names.child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .px_2()
                            .py_1()
                            // Over a phone's centered day numbers.
                            .when(compact, |d| d.px_0().text_center().truncate())
                            .text_size(c.ts(11.))
                            .text_color(rgb(c.muted))
                            .child(n),
                    );
                }
                grid = grid.child(names);
                for week in 0..days / 7 {
                    let mut row = div().flex().border_t_1().border_color(rgb(c.border));
                    for wd in 0..7 {
                        let day = from + Days::days((week * 7 + wd) as i64);
                        let inside = !month || day.month() == anchor.month();
                        let todays: Vec<&crate::sync::ical::Event> =
                            events.iter().filter(|e| on_day(e, day)).collect();
                        let more = todays.len().saturating_sub(shown);
                        // A phone's month is seven narrow columns: each day
                        // is its number (today's circled) over a dot for
                        // each event, up to three; tapping it opens the day
                        // with its events, as a click on a cell does.
                        if compact {
                            let spoken = if todays.is_empty() {
                                day.local(t!("dates-long-date"))
                            } else {
                                t!(
                                    "calendar-views-day-with-events",
                                    day = day.local(t!("dates-long-date")),
                                    count = todays.len()
                                )
                            };
                            row = row.child(
                                div()
                                    .id(SharedString::from(format!("month-{day}")))
                                    .debug_selector(move || format!("month-{day}"))
                                    .role(Role::Button)
                                    .aria_label(spoken)
                                    .flex_1()
                                    .min_w_0()
                                    .h(px(super::mobile::TOUCH + 12.))
                                    .flex()
                                    .flex_col()
                                    .items_center()
                                    .justify_center()
                                    .gap(px(4.))
                                    .when(!inside, |d| d.bg(rgb(c.bg)))
                                    .cursor_pointer()
                                    .active(move |s| s.bg(rgb(c.soft)))
                                    .on_click(cx.listener(move |this, _, w, cx| {
                                        this.handle(
                                            Action::Calendar(CalAction::OpenDay(day)),
                                            w,
                                            cx,
                                        )
                                    }))
                                    .child(
                                        div()
                                            .size(px(30.))
                                            .rounded_full()
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                            .text_size(px(16.))
                                            .when(day == today, |d| {
                                                d.bg(rgb(c.accent))
                                                    .text_color(rgb(c.on_accent))
                                                    .font_weight(FontWeight::SEMIBOLD)
                                            })
                                            .when(day != today, |d| {
                                                d.text_color(rgb(if inside {
                                                    c.text
                                                } else {
                                                    c.muted
                                                }))
                                            })
                                            .child(day.day().to_string()),
                                    )
                                    .child(div().h(px(6.)).flex().gap(px(3.)).children(
                                        todays.iter().take(3).map(|e| {
                                            div().size(px(6.)).rounded_full().bg(rgb(
                                                if e.cancelled { c.muted } else { color_of(e) },
                                            ))
                                        }),
                                    )),
                            );
                            continue;
                        }
                        // Several weeks name the month where one starts.
                        let number = if !month && (day.day() == 1 || week + wd == 0) {
                            day.local(t!("dates-month-day"))
                        } else {
                            day.day().to_string()
                        };
                        let mut cell = div()
                            .id(SharedString::from(format!("month-{day}")))
                            .debug_selector(move || format!("month-{day}"))
                            .flex_1()
                            .min_w_0()
                            .h(px(cell_h))
                            .p_1()
                            .flex()
                            .flex_col()
                            .gap(px(2.))
                            .when(wd > 0, |d| d.border_l_1())
                            .border_color(rgb(c.border))
                            .when(!inside, |d| d.bg(rgb(c.bg)))
                            .cursor_pointer()
                            .on_click(cx.listener(move |this, e: &ClickEvent, w, cx| {
                                if e.click_count() >= 1 {
                                    this.handle(Action::Calendar(CalAction::OpenDay(day)), w, cx)
                                }
                            }))
                            .child(
                                div()
                                    .text_size(c.ts(11.))
                                    .font_weight(if day == today {
                                        FontWeight::BOLD
                                    } else {
                                        FontWeight::NORMAL
                                    })
                                    .text_color(rgb(if day == today {
                                        c.accent
                                    } else if inside {
                                        c.text
                                    } else {
                                        c.muted
                                    }))
                                    .child(number),
                            );
                        for (k, e) in todays.iter().take(shown).enumerate() {
                            cell = cell.child(chip(e, format!("month-event-{day}-{k}"), day));
                        }
                        if more > 0 {
                            cell = cell.child(
                                div()
                                    .text_size(c.ts(10.))
                                    .text_color(rgb(c.muted))
                                    .child(t!("calendar-views-more", more = more)),
                            );
                        }
                        row = row.child(day_target(cell, day));
                    }
                    grid = grid.child(row);
                }
                grid.into_any_element()
            }
            _ => {
                // Day and Week: hour-by-hour time grid (00:00–23:00), with an
                // all-day strip above and overlapping events placed side-by-side.
                // A column for each day; a split Day view's, one for each
                // calendar shown instead: (its day, its calendar, its key in
                // the elements' ids, its heading).
                let split_cals = if view == CalendarView::Day && self.cal.split {
                    self.day_columns()
                } else {
                    Vec::new()
                };
                let split = split_cals.len() > 1;
                let cal_colors = self.calendar_colors();
                let cols: Vec<(NaiveDate, Option<String>, String, String)> = if split {
                    split_cals
                        .iter()
                        .enumerate()
                        .map(|(i, (href, name))| {
                            (
                                from,
                                Some(href.clone()),
                                format!("{from}-{i}"),
                                name.clone(),
                            )
                        })
                        .collect()
                } else {
                    (0..days)
                        .map(|i| {
                            let day = from + Days::days(i as i64);
                            let heading = day
                                .format(if days == 1 { "%A, %b %-d" } else { "%a %-d" })
                                .to_string();
                            (day, None, day.to_string(), heading)
                        })
                        .collect()
                };
                let ncols = cols.len();
                // Whether event `uid` is drawn in a column of calendar
                // `href`: one whose calendar has no column goes in the first.
                let in_col = |uid: &str, href: &Option<String>| match href {
                    None => true,
                    Some(h) => match calendar_of.get(uid) {
                        Some(cal) if split_cals.iter().any(|(s, _)| s == cal) => cal == h,
                        _ => split_cals.first().is_some_and(|(s, _)| s == h),
                    },
                };
                // The second time zone's hours, beside this computer's:
                // read on today, where it's shown, else the first day.
                let ruler_day = cols
                    .iter()
                    .map(|col| col.0)
                    .find(|d| *d == today)
                    .unwrap_or(from);
                let ruler = self.cal.second_zone.map(|z| (z, ruler_day));
                let gutter_w = if ruler.is_some() {
                    2. * GUTTER_WIDTH
                } else {
                    GUTTER_WIDTH
                };
                let mut day_headers = div()
                    .flex()
                    .bg(rgb(c.bg))
                    .border_b_1()
                    .border_color(rgb(c.border))
                    .child(self.zone_heads(ruler, from, days, GUTTER_WIDTH, cx));
                let mut has_all_day = false;
                let mut all_day_by_day: Vec<Vec<&crate::sync::ical::Event>> =
                    Vec::with_capacity(ncols);
                for (day, href, _, heading) in &cols {
                    let day = *day;
                    let all_day: Vec<&crate::sync::ical::Event> = events
                        .iter()
                        .filter(|e| e.all_day && on_day(e, day) && in_col(&e.uid, href))
                        .collect();
                    has_all_day |= !all_day.is_empty();
                    all_day_by_day.push(all_day);
                    day_headers = day_headers.child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .px_2()
                            .py(px(6.))
                            .border_l_1()
                            .border_color(rgb(c.border))
                            .text_size(c.ts(12.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(if day == today && !split {
                                c.accent
                            } else {
                                c.text
                            }))
                            .flex()
                            .items_center()
                            .gap(px(6.))
                            .when_some(
                                href.as_ref().and_then(|h| cal_colors.get(h).copied()),
                                |d, color| {
                                    d.child(
                                        div()
                                            .size(px(9.))
                                            .flex_shrink_0()
                                            .rounded_full()
                                            .bg(rgb(color)),
                                    )
                                },
                            )
                            .child(div().min_w_0().truncate().child(heading.clone())),
                    );
                }

                // The all-day strip; with a mouse always there, to drop an
                // event on a day (and so the grid doesn't move as a drag
                // starts).
                let all_day_row = (has_all_day || !phone).then(|| {
                    let mut row = div()
                        .flex()
                        .border_b_1()
                        .border_color(rgb(c.border))
                        .bg(rgb(c.surface))
                        .child(
                            div()
                                .w(px(gutter_w))
                                .flex_shrink_0()
                                .px_1()
                                .py_1()
                                .text_size(c.ts(10.))
                                .text_color(rgb(c.muted))
                                .child(t!("calendar-views-all-day")),
                        );
                    for (i, all_day) in all_day_by_day.iter().enumerate() {
                        let (day, key) = (cols[i].0, &cols[i].2);
                        let mut cell = div()
                            .id(SharedString::from(format!("allday-cell-{key}")))
                            .flex_1()
                            .min_w_0()
                            .min_h(px(24.))
                            .p_1()
                            .flex()
                            .flex_col()
                            .gap(px(2.))
                            .border_l_1()
                            .border_color(rgb(c.border));
                        for (k, e) in all_day.iter().enumerate() {
                            cell = cell.child(chip(e, format!("allday-{key}-{k}"), day));
                        }
                        row = row.child(day_target(cell, day));
                    }
                    row
                });

                let total_h = 24. * HOUR_HEIGHT;
                let mut gutter = div()
                    .w(px(GUTTER_WIDTH))
                    .flex_shrink_0()
                    .h(px(total_h))
                    .relative();
                for hour in 0..24u32 {
                    gutter = gutter.child(
                        div()
                            .absolute()
                            .top(px(hour as f32 * HOUR_HEIGHT + 2.))
                            .left_0()
                            .right(px(6.))
                            .text_size(c.ts(10.))
                            .text_color(rgb(c.muted))
                            .flex()
                            .justify_end()
                            .child(format!("{hour:02}:00")),
                    );
                }

                let mut columns = div()
                    .flex()
                    .h(px(total_h))
                    .children(ruler.map(|(z, d)| self.zone_ruler(z, d, GUTTER_WIDTH, total_h)))
                    .child(gutter);

                for (day, href, key, _) in &cols {
                    let day = *day;
                    let todays: Vec<&crate::sync::ical::Event> = events
                        .iter()
                        .filter(|e| !e.all_day && on_day(e, day) && in_col(&e.uid, href))
                        .collect();
                    let placed = layout_day_events(&todays, day);
                    let col_key = key.clone();
                    let mut col = div()
                        .id(SharedString::from(format!("time-col-{key}")))
                        .debug_selector(move || format!("time-col-{col_key}"))
                        .flex_1()
                        .min_w_0()
                        .h(px(total_h))
                        .relative()
                        .border_l_1()
                        .border_color(rgb(c.border));
                    if !phone {
                        // An email or task dragged here: blocked out where
                        // it's dropped.
                        col = self.block_time_target(col, day, key.clone(), cx);
                        // Where the event dragged would go, as the pointer
                        // moves over the column; saved there when dropped.
                        col = col
                            .on_drag_move(cx.listener(
                                move |this, e: &DragMoveEvent<EventDrag>, _, cx| {
                                    if !e.bounds.contains(&e.event.position) {
                                        return;
                                    }
                                    let d = e.drag(cx).clone();
                                    if d.all_day {
                                        return;
                                    }
                                    let y = f32::from(e.event.position.y - e.bounds.top());
                                    let (start, end) = dragged_to(&d, day, y);
                                    let next = GridDrag {
                                        key: d.key,
                                        uid: d.uid.clone(),
                                        occurrence: d.occurrence,
                                        label: d.label.clone(),
                                        day,
                                        start,
                                        end,
                                    };
                                    if this.cal.drag.as_ref() != Some(&next) {
                                        this.cal.drag = Some(next);
                                        cx.notify();
                                    }
                                },
                            ))
                            .on_drop(cx.listener(move |this, d: &EventDrag, w, cx| {
                                let to = this.cal.drag.take().filter(|g| g.key == d.key);
                                if d.all_day {
                                    return this.drop_on_day(d, day, w, cx);
                                }
                                match to {
                                    Some(g) if (g.start, g.end) != (d.start, d.end) => this.handle(
                                        Action::Calendar(CalAction::MoveEvent {
                                            uid: d.uid.clone(),
                                            occurrence: d.occurrence,
                                            start: g.start,
                                            end: g.end,
                                        }),
                                        w,
                                        cx,
                                    ),
                                    _ => cx.notify(),
                                }
                            }));
                    }

                    // Hour gridlines (0..24) across the column.
                    for hour in 0..24u32 {
                        col = col.child(
                            div()
                                .absolute()
                                .top(px(hour as f32 * HOUR_HEIGHT))
                                .left_0()
                                .right_0()
                                .h(px(HOUR_HEIGHT))
                                .when(hour > 0, |d| d.border_t_1().border_color(rgb(c.border))),
                        );
                    }

                    let column_end = day_start(day + Days::days(1));
                    // Positioned timed events, placed side-by-side when overlapping.
                    for (k, p) in placed.iter().enumerate() {
                        let e = p.event;
                        // The way there (Apple's travel time), above it.
                        if let Some((top, height, minutes)) =
                            travel_band(e, day, p.top).filter(|_| e.start >= day_start(day))
                        {
                            let band_key = format!("grid-travel-{key}-{k}");
                            col = col.child(
                                div()
                                    .id(SharedString::from(band_key.clone()))
                                    .debug_selector(move || band_key)
                                    .absolute()
                                    .top(px(top))
                                    .h(px(height))
                                    .left(relative(p.col as f32 / p.cols as f32))
                                    .w(relative(1. / p.cols as f32))
                                    .px(px(2.))
                                    .child(
                                        div()
                                            .size_full()
                                            .px(px(6.))
                                            .rounded_t(px(radius_xs()))
                                            .border_l_2()
                                            .border_color(rgb(color_of(e)))
                                            .bg(rgb(c.raised))
                                            .opacity(0.8)
                                            .overflow_hidden()
                                            .text_size(c.ts(10.))
                                            .text_color(rgb(c.muted))
                                            .when(height >= 14., |d| {
                                                d.child(t!(
                                                    "calendar-views-travel",
                                                    minutes = minutes
                                                ))
                                            }),
                                    ),
                            );
                        }
                        let uid = e.uid.clone();
                        let occurrence = e.recurrence_id;
                        let when = format!("{} – {}", time_of(e.start), time_of(e.end));
                        let left_frac = p.col as f32 / p.cols as f32;
                        let width_frac = 1. / p.cols as f32;
                        let tall = p.height >= 36.;
                        let can_move = movable(e);
                        let block_key = format!("grid-event-{key}-{k}");
                        let mut block = div()
                            .id(SharedString::from(block_key.clone()))
                            .debug_selector(move || block_key)
                            .absolute()
                            .top(px(p.top + 1.))
                            .h(px((p.height - 2.).max(18.)))
                            .left(relative(left_frac))
                            .w(relative(width_frac))
                            .px(px(2.))
                            .child(
                                div()
                                    .size_full()
                                    .px(px(6.))
                                    .py(px(2.))
                                    .rounded(px(radius_xs()))
                                    .bg(rgb(c.soft))
                                    .border_l_2()
                                    .border_color(rgb(color_of(e)))
                                    .overflow_hidden()
                                    .cursor_pointer()
                                    .hover(move |s| s.bg(rgb(c.border)))
                                    .child(
                                        div()
                                            .text_size(c.ts(11.))
                                            .font_weight(FontWeight::MEDIUM)
                                            .truncate()
                                            .child(e.summary.clone()),
                                    )
                                    .when(tall, |d| {
                                        d.child(
                                            div()
                                                .text_size(c.ts(10.))
                                                .text_color(rgb(c.muted))
                                                .truncate()
                                                .child(if e.location.is_empty() {
                                                    when
                                                } else {
                                                    format!("{when} · {}", e.location)
                                                }),
                                        )
                                    }),
                            )
                            .on_click(cx.listener(move |this, _, w, cx| {
                                this.handle(Action::EditEvent(uid.clone(), occurrence), w, cx)
                            }));
                        if can_move {
                            let value = drag_of(e, day, false);
                            // Where it was, dimmed while it's dragged.
                            let this_one = grid_drag
                                .is_some_and(|g| g.uid == e.uid && g.occurrence == e.recurrence_id);
                            block = block
                                .when(this_one, |d| d.opacity(0.35))
                                .on_drag(value, preview(false));
                            // Its end, dragged to make it longer or shorter,
                            // in the column it ends in.
                            if e.end <= column_end {
                                block = block.child(
                                    div()
                                        .id(SharedString::from(format!("grid-resize-{key}-{k}")))
                                        .absolute()
                                        .bottom_0()
                                        .left_0()
                                        .right_0()
                                        .h(px(6.))
                                        .cursor(CursorStyle::ResizeUpDown)
                                        .on_drag(drag_of(e, day, true), preview(false)),
                                );
                            }
                        }
                        col = col.child(block);
                    }

                    // The event dragged, where it would go.
                    if let Some(g) = grid_drag.filter(|g| g.day == day && in_col(&g.uid, href)) {
                        let from = day_start(day);
                        let span = (column_end - from).max(1) as f32;
                        let day_px = 24. * HOUR_HEIGHT;
                        let top = ((g.start.max(from) - from) as f32 / span * day_px).max(0.);
                        let bottom =
                            ((g.end.min(column_end) - from) as f32 / span * day_px).min(day_px);
                        let label = g.label.clone();
                        col = col.child(
                            div()
                                .id("grid-drag-ghost")
                                .debug_selector(|| "grid-drag-ghost".into())
                                .absolute()
                                .top(px(top + 1.))
                                .h(px((bottom - top - 2.).max(MIN_EVENT_HEIGHT)))
                                .left(px(2.))
                                .right(px(2.))
                                .px(px(6.))
                                .py(px(2.))
                                .rounded(px(radius_xs()))
                                .bg(rgb(c.raised))
                                .border_2()
                                .border_color(rgb(c.accent))
                                .shadow_md()
                                .overflow_hidden()
                                .child(
                                    div()
                                        .text_size(c.ts(11.))
                                        .font_weight(FontWeight::MEDIUM)
                                        .truncate()
                                        .child(label),
                                )
                                .child(
                                    div().text_size(c.ts(10.)).text_color(rgb(c.accent)).child(
                                        format!("{} – {}", time_of(g.start), time_of(g.end)),
                                    ),
                                ),
                        );
                    }

                    // An email or task dragged here, where it would go.
                    if let Some(g) = self
                        .cal
                        .block_ghost
                        .as_ref()
                        .filter(|g| dragging && g.column == *key)
                    {
                        col = col.child(self.block_ghost_view(g, day, column_end));
                    }

                    // Current time indicator on today's column.
                    if day == today {
                        col = col.child(
                            div()
                                .absolute()
                                .top(px(now_y))
                                .left_0()
                                .right_0()
                                .h(px(2.))
                                .bg(rgb(c.accent))
                                .child(
                                    div()
                                        .absolute()
                                        .top(px(-3.))
                                        .left(px(-4.))
                                        .size(px(8.))
                                        .rounded_full()
                                        .bg(rgb(c.accent)),
                                ),
                        );
                    }

                    columns = columns.child(col);
                }

                // On a phone the grid's own scroll fits the screen, under
                // the bar and the view's controls, so both it and the page
                // around it can be scrolled; and a week keeps columns wide
                // enough to read, scrolling sideways, rather than seven of
                // a phone's width.
                let grid_h = if phone {
                    (self.window_height.get() - 300.).clamp(280., GRID_VIEWPORT_HEIGHT)
                } else {
                    GRID_VIEWPORT_HEIGHT
                };
                let grid = div()
                    .id("calendar-time-grid")
                    .debug_selector(|| "calendar-time-grid".into())
                    .flex()
                    .flex_col()
                    .border_1()
                    .border_color(rgb(c.border))
                    .rounded(px(radius_sm()))
                    .overflow_hidden()
                    .when(compact && ncols > 1, |d| {
                        d.min_w(px(gutter_w + ncols as f32 * PHONE_DAY_WIDTH))
                    })
                    .child(day_headers)
                    .children(all_day_row)
                    .child(
                        div()
                            .id("calendar-time-grid-scroll")
                            .track_scroll(&self.cal.grid_scroll)
                            .h(px(grid_h))
                            .overflow_y_scroll()
                            .child(columns),
                    );
                if compact && ncols > 1 {
                    div()
                        .id("calendar-week-scroll")
                        .debug_selector(|| "calendar-week-scroll".into())
                        .w_full()
                        .overflow_x_scroll()
                        .child(grid)
                        .into_any_element()
                } else {
                    grid.into_any_element()
                }
            }
        };
        Some(grid)
    }

    /// The year: its twelve months, each day with events marked (more
    /// strongly the more it has); a day opens it, a month's name the month.
    fn year_grid(&self, cx: &Context<Self>) -> AnyElement {
        let c = self.colors();
        let phone = self.calendar_compact();
        let (first, days) = period(CalendarView::Year, self.cal.anchor);
        let today = Local::now().date_naive();
        let mut busy: HashMap<NaiveDate, usize> = HashMap::new();
        for e in self.workspace_agenda(day_start(first), day_start(first + Days::days(days as i64)))
        {
            let (Some(from), last) = (
                start_day(&e),
                if e.all_day {
                    chrono::DateTime::from_timestamp(e.end.max(e.start + 1) - 1, 0)
                        .map(|t| t.date_naive())
                } else {
                    Local
                        .timestamp_opt(e.end.max(e.start + 1) - 1, 0)
                        .single()
                        .map(|t| t.date_naive())
                },
            ) else {
                continue;
            };
            let last = last.unwrap_or(from).min(from + Days::days(366));
            let mut day = from.max(first);
            while day <= last {
                *busy.entry(day).or_default() += 1;
                day += Days::days(1);
            }
        }
        let names = weekday_names();
        let mut months = div()
            .id("calendar-year")
            .debug_selector(|| "calendar-year".into())
            .flex()
            .flex_wrap()
            .gap_4();
        for m in 1..=12u32 {
            let Some(start) = NaiveDate::from_ymd_opt(first.year(), m, 1) else {
                continue;
            };
            let lead = start.weekday().num_days_from_monday() as i64;
            let mut table = div()
                .flex()
                .flex_col()
                .gap(px(2.))
                .child(div().flex().children(names.iter().map(|(_, n)| {
                    div()
                        .flex_1()
                        .min_w_0()
                        .text_center()
                        .truncate()
                        .text_size(c.ts(9.5))
                        .text_color(rgb(c.muted))
                        .child(n.chars().take(2).collect::<String>())
                })));
            for week in 0..6i64 {
                let mut row = div().flex();
                for wd in 0..7i64 {
                    let day = start + Days::days(week * 7 + wd - lead);
                    if day.month() != m {
                        row = row.child(div().flex_1().h(px(24.)));
                        continue;
                    }
                    let count = busy.get(&day).copied().unwrap_or(0);
                    let spoken = if count == 0 {
                        day.local(t!("dates-long-date"))
                    } else {
                        t!(
                            "calendar-views-day-with-events",
                            day = day.local(t!("dates-long-date")),
                            count = count
                        )
                    };
                    row = row.child(
                        div()
                            .id(SharedString::from(format!("year-{day}")))
                            .debug_selector(move || format!("year-{day}"))
                            .role(Role::Button)
                            .aria_label(spoken)
                            .flex_1()
                            .h(px(24.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .hover(move |s| s.bg(rgb(c.soft)))
                            .rounded_full()
                            .text_size(c.ts(11.))
                            .when(count > 0 && day != today, |d| {
                                d.font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(c.accent))
                                    .bg(rgba((c.accent << 8) | if count > 2 { 0x40 } else { 0x1f }))
                            })
                            .when(day == today, |d| {
                                d.bg(rgb(c.accent))
                                    .text_color(rgb(c.on_accent))
                                    .font_weight(FontWeight::BOLD)
                            })
                            .child(day.day().to_string())
                            .on_click(cx.listener(move |this, _, w, cx| {
                                this.handle(Action::Calendar(CalAction::OpenDay(day)), w, cx)
                            })),
                    );
                }
                table = table.child(row);
            }
            months = months.child(
                div()
                    .when(!phone, |d| d.w(px(244.)))
                    .when(phone, |d| d.w(relative(0.46)))
                    .flex_shrink_0()
                    .p_2()
                    .rounded(px(radius_md()))
                    .border_1()
                    .border_color(rgb(c.border))
                    .bg(rgb(c.raised))
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(
                        div()
                            .id(SharedString::from(format!("year-month-{m}")))
                            .debug_selector(move || format!("year-month-{m}"))
                            .role(Role::Button)
                            .px_1()
                            .text_size(c.ts(13.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(
                                if today.year() == first.year() && today.month() == m {
                                    c.accent
                                } else {
                                    c.text
                                },
                            ))
                            .cursor_pointer()
                            .hover(|s| s.underline())
                            .child(start.local(t!("dates-month-year")))
                            .on_click(cx.listener(move |this, _, w, cx| {
                                this.handle(Action::Calendar(CalAction::OpenMonth(start)), w, cx)
                            })),
                    )
                    .child(table),
            );
        }
        months.into_any_element()
    }

    /// The period the calendar shows, as its toolbar names it.
    fn period_title(&self) -> String {
        let anchor = self.cal.anchor;
        let span = |from: NaiveDate, days: i64| {
            format!(
                "{} – {}",
                from.local(t!("dates-month-day")),
                (from + Days::days(days - 1)).local(t!("dates-month-day-year"))
            )
        };
        match self.cal.view {
            CalendarView::Agenda => t!("calendar-coming-up").to_owned(),
            CalendarView::Month => anchor.local(t!("dates-month-year")),
            CalendarView::Week | CalendarView::MultiWeek => {
                let (from, days) = period(self.cal.view, anchor);
                span(from, days as i64)
            }
            CalendarView::Day => anchor.local(t!("dates-long-date")),
            CalendarView::Year => anchor.year().to_string(),
        }
    }

    /// An event dropped on another day: moved there by as many days,
    /// keeping its time.
    fn drop_on_day(
        &mut self,
        d: &EventDrag,
        day: NaiveDate,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.cal.drag = None;
        let days = (day - d.from_day).num_days();
        if days == 0 {
            cx.notify();
            return;
        }
        self.handle(
            Action::Calendar(CalAction::MoveEvent {
                uid: d.uid.clone(),
                occurrence: d.occurrence,
                start: shift_days(d.start, days, d.all_day),
                end: shift_days(d.end, days, d.all_day),
            }),
            w,
            cx,
        );
    }

    /// Saves an event dragged to another time or day (one repeat of a
    /// repeating event alone), showing it there meanwhile; the guests of
    /// one you organize are sent the new time.
    fn move_event(
        &mut self,
        uid: String,
        occurrence: Option<i64>,
        start: i64,
        end: i64,
        cx: &mut Context<Self>,
    ) {
        let Some(stored) = self.backend.stored_event(&uid) else {
            return;
        };
        let organizer = (!stored.event.attendees.is_empty())
            .then(|| self.organizer_account(&stored.event))
            .flatten();
        self.cal.moving = Some(Moving {
            uid: uid.clone(),
            occurrence,
            start,
            end,
        });
        self.task(
            cx,
            move |b| {
                let saved = b.move_event(&uid, occurrence, start, end)?;
                Ok(match organizer {
                    Some(a) => b.send_invitations(&a, &saved.event.uid)?,
                    None => 0,
                })
            },
            |this, told, cx| {
                this.cal.moving = None;
                match told {
                    Ok(0) => this.notice(t!("calendar-views-event-moved"), false, cx),
                    Ok(n) => {
                        this.notice(t!("calendar-views-event-moved-and-told", n = n), false, cx)
                    }
                    Err(e) => this.notice(format!("{e:#}"), true, cx),
                }
                cx.notify();
            },
        );
    }

    /// Prints the period the calendar shows (the agenda: what's coming up)
    /// through the system's print dialog.
    fn print_calendar(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let view = self.cal.view;
        let (from, days) = period(view, self.cal.anchor);
        let events = if view == CalendarView::Agenda {
            let now = chrono::Utc::now().timestamp();
            self.workspace_agenda(now, now + 366 * 86_400)
                .into_iter()
                .take(200)
                .collect()
        } else {
            self.workspace_agenda(
                day_start(from) - 86_400,
                day_start(from + Days::days(days as i64)) + 86_400,
            )
        };
        let html = super::calendar_print::calendar_html(
            view,
            from,
            days,
            self.cal.anchor,
            Local::now().date_naive(),
            &events,
            &self.event_colors(),
        );
        self.print_document(self.period_title(), html, w, cx);
    }

    /// The calendar's toolbar: the period shown with buttons to step
    /// through it, the views, the calendar's settings and a new event.
    pub(super) fn calendar_toolbar(&self, can_add: bool, cx: &Context<Self>) -> AnyElement {
        let c = self.colors();
        let act = |a: CalAction| Action::Calendar(a);
        let view = self.cal.view;
        let phone = self.mobile.on;
        let compact = self.calendar_compact();
        let title = self.period_title();
        // Several weeks are a grid too narrow to read on a phone.
        let views = [
            (t!("calendar-views-agenda"), CalendarView::Agenda),
            (t!("calendar-views-day"), CalendarView::Day),
            (t!("calendar-views-week"), CalendarView::Week),
            (t!("calendar-views-multi-week"), CalendarView::MultiWeek),
            (t!("calendar-views-month"), CalendarView::Month),
            (t!("calendar-views-year"), CalendarView::Year),
        ];
        let switcher = div()
            .when(!compact, |d| d.w(px(500.)))
            .when(compact, |d| d.w_full())
            .child(
                self.segmented(
                    "calendar-view",
                    views
                        .into_iter()
                        .filter(|(_, v)| !compact || *v != CalendarView::MultiWeek)
                        .map(|(label, v)| (label.to_owned(), act(CalAction::View(v)), view == v))
                        .collect(),
                    cx,
                ),
            );
        // Back, today and on: one control, as calendars have it.
        let stepper = (view != CalendarView::Agenda).then(|| {
            div()
                .flex_shrink_0()
                .flex()
                .items_center()
                .p(px(2.))
                .gap(px(2.))
                .rounded(px(radius_md()))
                .border_1()
                .border_color(rgb(c.border))
                .bg(rgb(c.raised))
                .child(self.icon_action(
                    "calendar-prev",
                    t!("calendar-views-previous"),
                    "chevron-left",
                    act(CalAction::Previous),
                    cx,
                ))
                .child(
                    div()
                        .id("calendar-today")
                        .debug_selector(|| "calendar-today".into())
                        .role(Role::Button)
                        .aria_label(t!("calendar-views-today"))
                        .focusable()
                        .tab_stop(true)
                        .focus_visible(move |s| s.border_2().border_color(rgb(c.accent)))
                        .h(px(if phone { super::mobile::TOUCH } else { 30. }))
                        .px_3()
                        .flex()
                        .items_center()
                        .rounded(px(radius_sm()))
                        .cursor_pointer()
                        .text_size(c.ts(12.5))
                        .font_weight(FontWeight::MEDIUM)
                        .hover(move |s| s.bg(rgb(c.soft)))
                        .child(t!("calendar-views-today"))
                        .on_click(cx.listener(move |this, _, w, cx| {
                            this.handle(Action::Calendar(CalAction::Today), w, cx)
                        })),
                )
                .child(self.icon_action(
                    "calendar-next",
                    t!("calendar-views-next"),
                    "chevron-right",
                    act(CalAction::Next),
                    cx,
                ))
        });
        // A phone's views are a row of their own, under the period.
        let (inline, below) = if compact {
            (None, Some(switcher))
        } else {
            (Some(switcher), None)
        };
        let row = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_x_3()
            .gap_y_2()
            .child(
                div()
                    .id("calendar-period")
                    .debug_selector(|| "calendar-period".into())
                    .role(Role::Heading)
                    .flex_1()
                    .min_w(px(180.))
                    .text_size(c.ts(22.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .truncate()
                    .child(title),
            )
            .children(stepper)
            .children(inline)
            // A day can be shown a column for each calendar.
            .when(
                view == CalendarView::Day && self.day_columns().len() > 1,
                |d| {
                    let on = self.cal.split;
                    d.child(self.choice_chip(
                        "calendar-day-split".into(),
                        t!("calendar-views-by-calendar").into(),
                        String::new(),
                        None,
                        on,
                        act(CalAction::Split(!on)),
                        cx,
                    ))
                },
            )
            // Emails and tasks to block out time for, beside the grids.
            .when(
                !matches!(view, CalendarView::Agenda | CalendarView::Year),
                |d| {
                    let on = self.cal.plan;
                    d.child(self.choice_chip(
                        "calendar-plan".into(),
                        t!("calendar-views-plan").into(),
                        t!("calendar-views-plan-tip").into(),
                        None,
                        on,
                        act(CalAction::Plan(!on)),
                        cx,
                    ))
                },
            )
            // A second time zone beside the time grid's hours.
            .when(
                matches!(view, CalendarView::Day | CalendarView::Week),
                |d| {
                    d.child(self.icon_action(
                        "calendar-zones-toggle",
                        t!("calendar-views-time-zones"),
                        "globe",
                        act(CalAction::Zones(!self.cal.zones_open)),
                        cx,
                    ))
                },
            )
            // Phones and tablets print where the system does.
            .when(crate::display::html::print::printing_available(), |d| {
                d.child(self.icon_action(
                    "calendar-print",
                    t!("calendar-views-print"),
                    "print",
                    act(CalAction::Print),
                    cx,
                ))
            })
            .child(self.icon_action(
                "calendar-manage",
                t!("calendar-views-calendar-settings"),
                "settings",
                act(CalAction::Manage(true)),
                cx,
            ))
            .when(can_add, |d| {
                d.child(self.button(
                    "event-new",
                    t!("calendar-new-event-2"),
                    "plus",
                    Action::NewEvent,
                    true,
                    cx,
                ))
            });
        div()
            .id("calendar-toolbar")
            .debug_selector(|| "calendar-toolbar".into())
            .flex()
            .flex_col()
            .gap_3()
            .child(row)
            .children(below)
            .when(
                matches!(view, CalendarView::Day | CalendarView::Week),
                |d| d.children(self.zone_chooser(cx)),
            )
            .into_any_element()
    }

    /// The agenda: what's coming up in the next year, by day.
    pub(super) fn calendar_agenda(&self, cx: &Context<Self>) -> AnyElement {
        let c = self.colors();
        let now = chrono::Utc::now().timestamp();
        let today = Local::now().date_naive();
        let coming: Vec<crate::sync::ical::Event> = self
            .workspace_agenda(now, now + 366 * 86_400)
            .into_iter()
            .take(60)
            .collect();
        let event_colors = self.event_colors();
        let list = div()
            .id("calendar-events")
            .debug_selector(|| "calendar-events".into())
            .role(Role::List)
            .aria_label(t!("calendar-coming-events"))
            .flex()
            .flex_col()
            .gap_5();
        if coming.is_empty() {
            return list
                .child(
                    div()
                        .py_10()
                        .px_6()
                        .flex()
                        .flex_col()
                        .items_center()
                        .gap_3()
                        .rounded(px(radius_lg()))
                        .border_1()
                        .border_color(rgb(c.border))
                        .child(
                            div()
                                .size(px(44.))
                                .rounded_full()
                                .bg(rgb(Hue::Red.tint(c)))
                                .flex()
                                .items_center()
                                .justify_center()
                                .child(icon_el("calendar", 20., Hue::Red.ink(c))),
                        )
                        .child(
                            div()
                                .text_size(c.ts(13.))
                                .text_color(rgb(c.muted))
                                .child(t!("calendar-nothing-coming-up")),
                        ),
                )
                .into_any_element();
        }
        // The day each is listed under: what started before today is
        // listed under today.
        let day_of = |e: &crate::sync::ical::Event| {
            let day = if e.all_day {
                chrono::DateTime::from_timestamp(e.start, 0).map(|t| t.date_naive())
            } else {
                Local
                    .timestamp_opt(e.start, 0)
                    .single()
                    .map(|t| t.date_naive())
            };
            day.unwrap_or(today).max(today)
        };
        let mut days: Vec<(NaiveDate, Vec<crate::sync::ical::Event>)> = Vec::new();
        for e in coming {
            let day = day_of(&e);
            match days.last_mut() {
                Some((d, events)) if *d == day => events.push(e),
                _ => days.push((day, vec![e])),
            }
        }
        let count: usize = days.iter().map(|(_, e)| e.len()).sum();
        let mut index = 0;
        let mut out = list;
        for (day, events) in days {
            let date = if day.year() == today.year() {
                day.local(t!("dates-weekday-month-day"))
            } else {
                day.local(t!("dates-weekday-month-day-year"))
            };
            let (name, date) = if day == today {
                (t!("calendar-views-today").to_owned(), Some(date))
            } else if day == today + Days::days(1) {
                (t!("calendar-views-tomorrow").to_owned(), Some(date))
            } else {
                (date, None)
            };
            let mut card = div()
                .rounded(px(radius_lg()))
                .border_1()
                .border_color(rgb(c.border))
                .bg(rgb(c.raised))
                .overflow_hidden()
                .flex()
                .flex_col();
            for (n, e) in events.into_iter().enumerate() {
                let i = index;
                index += 1;
                let when = super::calendar::event_when(&e);
                let spoken = format!(
                    "{}, {when}{}",
                    e.summary,
                    if e.location.is_empty() {
                        String::new()
                    } else {
                        format!(", {}", e.location)
                    }
                );
                let time = if e.all_day {
                    div()
                        .text_size(c.ts(12.))
                        .text_color(rgb(c.muted))
                        .child(t!("calendar-views-all-day"))
                } else {
                    div()
                        .flex()
                        .flex_col()
                        .child(
                            div()
                                .text_size(c.ts(12.5))
                                .font_weight(FontWeight::MEDIUM)
                                .child(time_of(e.start)),
                        )
                        .child(
                            div()
                                .text_size(c.ts(11.5))
                                .text_color(rgb(c.muted))
                                .child(time_of(e.end)),
                        )
                };
                card = card.child(
                    div()
                        .id(SharedString::from(format!("event-{i}")))
                        .debug_selector(move || format!("event-{i}"))
                        .role(Role::ListItem)
                        .aria_label(spoken)
                        .aria_position_in_set(i + 1)
                        .aria_size_of_set(count)
                        .focusable()
                        .tab_stop(true)
                        .focus_visible(move |s| s.border_2().border_color(rgb(c.accent)))
                        .px_4()
                        .py(px(10.))
                        .when(n > 0, |d| d.border_t_1().border_color(rgb(c.border)))
                        .cursor_pointer()
                        .hover(move |s| s.bg(rgb(c.surface)))
                        .flex()
                        .items_center()
                        .gap_3()
                        .child(div().w(px(64.)).flex_shrink_0().child(time))
                        .child(
                            div()
                                .w(px(3.))
                                .h(px(30.))
                                .flex_shrink_0()
                                .rounded_full()
                                .bg(rgb(event_colors
                                    .get(&e.uid)
                                    .copied()
                                    .unwrap_or(first_calendar_color(c)))),
                        )
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .flex()
                                .flex_col()
                                .gap(px(2.))
                                .child(
                                    div()
                                        .text_size(c.ts(13.5))
                                        .font_weight(FontWeight::MEDIUM)
                                        .truncate()
                                        .child(e.summary.clone()),
                                )
                                .when(!e.location.is_empty(), |d| {
                                    d.child(
                                        div()
                                            .text_size(c.ts(11.5))
                                            .text_color(rgb(c.muted))
                                            .truncate()
                                            .child(e.location.clone()),
                                    )
                                }),
                        )
                        .children(e.meeting().filter(|_| !e.cancelled).map(|m| {
                            let label = m.label();
                            self.join_chip(format!("event-join-{i}"), m.url, label, cx)
                        }))
                        .on_click({
                            let uid = e.uid.clone();
                            let occurrence = e.recurrence_id;
                            cx.listener(move |this, _, w, cx| {
                                this.handle(Action::EditEvent(uid.clone(), occurrence), w, cx)
                            })
                        }),
                );
            }
            out = out.child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(
                        div()
                            .px_1()
                            .flex()
                            .items_baseline()
                            .gap_2()
                            .child(
                                div()
                                    .text_size(c.ts(13.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(if day == today { c.accent } else { c.text }))
                                    .child(name),
                            )
                            .children(date.map(|d| {
                                div().text_size(c.ts(12.)).text_color(rgb(c.muted)).child(d)
                            })),
                    )
                    .child(card),
            );
        }
        out.into_any_element()
    }

    /// Calendar or Contacts in place of the list and reader.
    pub(super) fn app_view_page(
        &self,
        view: AppView,
        corners: Corners<Pixels>,
        cx: &Context<Self>,
    ) -> AnyElement {
        let c = self.colors();
        let (title, page) = match view {
            AppView::Calendar => (t!("calendar-views-calendar"), self.calendar_page(cx)),
            AppView::Contacts => (t!("calendar-views-contacts"), self.contacts_page(cx)),
            AppView::Tasks => (t!("calendar-views-tasks"), self.tasks_page(cx)),
            AppView::Notes => (t!("notes-notes"), self.notes_page(cx)),
            AppView::Search => (t!("everywhere-title"), self.everywhere_page(cx)),
            // A list and a preview of its own, which scroll themselves.
            AppView::Attachments => return self.attachments_page(corners, false, cx),
            AppView::LocalFolders => return self.local_folders_page(corners, false, cx),
        };
        div()
            .id("app-view")
            .debug_selector(|| "app-view".into())
            .flex_1()
            .min_w_0()
            .h_full()
            .flex()
            .flex_col()
            .bg(rgb(c.surface))
            .rounded_bl(corners.bottom_left)
            .rounded_br(corners.bottom_right)
            .child(
                div()
                    .h(px(57.))
                    .flex_shrink_0()
                    .px_4()
                    .flex()
                    .items_center()
                    .gap_2()
                    .border_b_1()
                    .border_color(rgb(c.border))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .text_size(c.ts(16.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(title),
                    )
                    .child(self.button(
                        "app-view-close",
                        t!("calendar-views-back-to-mail"),
                        // Back, as the reader's Back to messages: this goes
                        // back to the mail rather than closing anything.
                        "arrow-left",
                        Action::Calendar(CalAction::Close),
                        false,
                        cx,
                    )),
            )
            .child(
                div()
                    .id("app-view-scroll")
                    .track_scroll(&self.cal.scroll)
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .p_6()
                    .child(div().max_w(px(1100.)).child(page)),
            )
            .into_any_element()
    }

    /// The sidebar's Calendar, Tasks, Notes, Contacts, Attachments and
    /// Local Folders entries
    /// (Tasks with how many are due today or overdue).
    pub(super) fn app_view_links(&self, collapsed: bool, cx: &Context<Self>) -> AnyElement {
        let c = self.colors();
        let due_now = self.tasks_due_now();
        let item = |id: &'static str, label: &'static str, icon: &'static str, view: AppView| {
            let count = (view == AppView::Tasks && due_now > 0 && !collapsed).then_some(due_now);
            let active = self.app_view == Some(view);
            let hue = view.hue();
            let spoken = match count {
                Some(n) => format!("{label}, {n}"),
                None => label.to_owned(),
            };
            div()
                .id(id)
                .debug_selector(move || id.into())
                // Reached with Tab and named, as the sidebar's other
                // buttons are.
                .role(Role::Button)
                .aria_label(spoken)
                .aria_selected(active)
                .focusable()
                .tab_stop(true)
                .focus_visible(move |s| s.border_2().border_color(rgb(c.accent)))
                .h(px(30.))
                .px_2()
                .rounded(px(radius_sm()))
                .flex()
                .items_center()
                .gap_2()
                .when(collapsed, |d| d.justify_center().w(px(36.)))
                .cursor_pointer()
                .text_size(c.ts(13.))
                .when(active, |d| d.bg(rgb(hue.tint(c))))
                .hover(move |s| s.bg(rgb(c.surface)))
                .text_color(rgb(if active { c.text } else { c.muted }))
                .when(!collapsed, |d| d.child(div().size(px(12.))))
                .child(icon_el(icon, 15., hue.ink(c)))
                .when(!collapsed, |d| {
                    d.child(div().flex_1().min_w_0().child(label))
                })
                .when_some(count, |d, n| {
                    d.child(
                        div()
                            .text_size(c.ts(11.))
                            .text_color(rgb(c.muted))
                            .child(n.to_string()),
                    )
                })
                .tooltip(move |w, cx| {
                    let tip = if view == AppView::Attachments {
                        keys(&shortcuts::tip(label, "attachments", cx))
                    } else {
                        label.to_owned()
                    };
                    Tooltip::new(tip).build(w, cx)
                })
                .on_click(cx.listener(move |this, _, w, cx| {
                    let action = if this.app_view == Some(view) {
                        CalAction::Close
                    } else {
                        CalAction::Open(view)
                    };
                    this.handle(Action::Calendar(action), w, cx)
                }))
        };
        div()
            .flex()
            .flex_col()
            .gap(px(1.))
            .mt_2()
            .when(collapsed, |d| d.items_center())
            // Mail and tasks dragged over it open the calendar, to drop
            // them on (`time_blocks.rs`).
            .child(self.calendar_spring(
                item(
                    "open-calendar",
                    AppView::Calendar.label(),
                    AppView::Calendar.icon(),
                    AppView::Calendar,
                ),
                cx,
            ))
            .child(item(
                "open-tasks",
                AppView::Tasks.label(),
                AppView::Tasks.icon(),
                AppView::Tasks,
            ))
            .child(item(
                "open-notes",
                AppView::Notes.label(),
                AppView::Notes.icon(),
                AppView::Notes,
            ))
            .child(item(
                "open-contacts",
                AppView::Contacts.label(),
                AppView::Contacts.icon(),
                AppView::Contacts,
            ))
            .child(item(
                "open-attachments",
                AppView::Attachments.label(),
                AppView::Attachments.icon(),
                AppView::Attachments,
            ))
            .child(item(
                "open-local-folders",
                AppView::LocalFolders.label(),
                AppView::LocalFolders.icon(),
                AppView::LocalFolders,
            ))
            .child(item(
                "open-search-everything",
                AppView::Search.label(),
                AppView::Search.icon(),
                AppView::Search,
            ))
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::prelude::v1::test;

    #[test]
    fn custom_rules_cover_daily_weekly_monthly_and_yearly() {
        let mut days = [false; 7];
        days[0] = true;
        days[2] = true;
        let until = NaiveDate::from_ymd_opt(2027, 6, 30);

        let weekly = custom_rule(&CustomRuleSpec {
            freq: Freq::Weekly,
            interval: 2,
            days,
            ends: Ends::After,
            count: 10,
            ..Default::default()
        });
        assert_eq!(weekly, "FREQ=WEEKLY;INTERVAL=2;BYDAY=MO,WE;COUNT=10");
        assert!(crate::sync::ical::Rule::expandable(&weekly));

        let monthly_day = custom_rule(&CustomRuleSpec {
            freq: Freq::Monthly,
            interval: 1,
            pattern: PatternMode::OnDayOfMonth,
            month_days: vec![1, 15],
            ends: Ends::On,
            until,
            ..Default::default()
        });
        assert_eq!(
            monthly_day,
            "FREQ=MONTHLY;BYMONTHDAY=1,15;UNTIL=20270630T235959Z"
        );
        assert!(crate::sync::ical::Rule::expandable(&monthly_day));

        let monthly_nth = custom_rule(&CustomRuleSpec {
            freq: Freq::Monthly,
            interval: 1,
            pattern: PatternMode::OnNthWeekday,
            ordinal: Ordinal::Last,
            nth_target: NthTarget::Fri,
            ..Default::default()
        });
        assert_eq!(monthly_nth, "FREQ=MONTHLY;BYDAY=-1FR");
        assert!(crate::sync::ical::Rule::expandable(&monthly_nth));
        assert_eq!(
            crate::sync::ical::Rule::parse(&monthly_nth)
                .unwrap()
                .describe(),
            "Every month on the last Friday"
        );

        let monthly_last_weekday = custom_rule(&CustomRuleSpec {
            freq: Freq::Monthly,
            interval: 1,
            pattern: PatternMode::OnNthWeekday,
            ordinal: Ordinal::Last,
            nth_target: NthTarget::Weekday,
            ..Default::default()
        });
        assert_eq!(
            monthly_last_weekday,
            "FREQ=MONTHLY;BYDAY=MO,TU,WE,TH,FR;BYSETPOS=-1"
        );
        assert!(crate::sync::ical::Rule::expandable(&monthly_last_weekday));
        assert_eq!(
            crate::sync::ical::Rule::parse(&monthly_last_weekday)
                .unwrap()
                .describe(),
            "Every month on the last weekday"
        );

        let mut nov = [false; 12];
        nov[10] = true;
        let yearly_nth = custom_rule(&CustomRuleSpec {
            freq: Freq::Yearly,
            interval: 1,
            months: nov,
            pattern: PatternMode::OnNthWeekday,
            ordinal: Ordinal::Fourth,
            nth_target: NthTarget::Thu,
            ..Default::default()
        });
        assert_eq!(yearly_nth, "FREQ=YEARLY;BYMONTH=11;BYDAY=4TH");
        assert!(crate::sync::ical::Rule::expandable(&yearly_nth));
        assert_eq!(
            crate::sync::ical::Rule::parse(&yearly_nth)
                .unwrap()
                .describe(),
            "Every year in November on the fourth Thursday"
        );
    }

    #[test]
    fn custom_rules_repeat_in_other_calendars() {
        let adar = custom_rule(&CustomRuleSpec {
            freq: Freq::Yearly,
            interval: 1,
            pattern: PatternMode::OnDayOfMonth,
            month_days: vec![8],
            scale: "hebrew".into(),
            scale_months: parse_scale_months("5L").unwrap(),
            skip: SkipMode::Forward,
            ..Default::default()
        });
        assert_eq!(
            adar,
            "RSCALE=HEBREW;FREQ=YEARLY;BYMONTH=5L;BYMONTHDAY=8;SKIP=FORWARD"
        );
        assert!(crate::sync::ical::Rule::expandable(&adar));
        assert!(crate::sync::ical::Rule::understood(&adar));

        // The start's month in that calendar, where none is typed.
        let new_year = custom_rule(&CustomRuleSpec {
            freq: Freq::Yearly,
            interval: 1,
            scale: "chinese".into(),
            ..Default::default()
        });
        assert_eq!(new_year, "RSCALE=CHINESE;FREQ=YEARLY");

        // Gregorian with SKIP says RSCALE=GREGORIAN (RFC 7529 §4.1).
        let leap_day = custom_rule(&CustomRuleSpec {
            freq: Freq::Yearly,
            interval: 1,
            months: [
                false, true, false, false, false, false, false, false, false, false, false, false,
            ],
            month_days: vec![29],
            scale: "gregorian".into(),
            skip: SkipMode::Backward,
            ..Default::default()
        });
        assert_eq!(
            leap_day,
            "RSCALE=GREGORIAN;FREQ=YEARLY;BYMONTH=2;BYMONTHDAY=29;SKIP=BACKWARD"
        );

        // Days and weeks are every calendar's: no RSCALE, no SKIP.
        let weekly = custom_rule(&CustomRuleSpec {
            freq: Freq::Weekly,
            interval: 1,
            scale: "hebrew".into(),
            skip: SkipMode::Forward,
            ..Default::default()
        });
        assert_eq!(weekly, "FREQ=WEEKLY");

        assert_eq!(
            parse_scale_months("6, 5l 5L"),
            Some(vec![(5, true), (6, false)])
        );
        assert_eq!(parse_scale_months(""), Some(Vec::new()));
        assert_eq!(parse_scale_months("Adar"), None);
        assert_eq!(parse_scale_months("15"), None);
        assert_eq!(SkipMode::of("forward"), SkipMode::Forward);
        assert!(is_gregorian("") && is_gregorian("GREGORIAN") && !is_gregorian("hebrew"));
    }

    #[test]
    fn travel_time_is_a_band_above_the_event() {
        let day = NaiveDate::from_ymd_opt(2026, 11, 24).unwrap();
        let mut e = crate::sync::ical::Event {
            uid: "t".into(),
            start: day_start(day) + 9 * 3600,
            end: day_start(day) + 10 * 3600,
            ..Default::default()
        };
        assert_eq!(travel_band(&e, day, 9. * HOUR_HEIGHT), None);
        e.set_travel_time(Some(1800));
        let (top, height, minutes) = travel_band(&e, day, 9. * HOUR_HEIGHT).unwrap();
        assert_eq!(minutes, 30);
        assert!((height - HOUR_HEIGHT / 2.).abs() < 0.01);
        assert!((top + height - 9. * HOUR_HEIGHT).abs() < 0.01);
        // Early in the day: cut at midnight.
        let (top, height, _) = travel_band(&e, day, HOUR_HEIGHT / 4.).unwrap();
        assert_eq!(top, 0.);
        assert!((height - HOUR_HEIGHT / 4.).abs() < 0.01);
    }

    #[test]
    fn time_grid_places_overlapping_events_side_by_side() {
        let day = NaiveDate::from_ymd_opt(2026, 11, 24).unwrap();
        let base = day_start(day);
        let mk = |uid: &str, h0: i64, h1: i64| crate::sync::ical::Event {
            uid: uid.into(),
            summary: uid.into(),
            start: base + h0 * 3600,
            end: base + h1 * 3600,
            ..Default::default()
        };
        let a = mk("a", 9, 11);
        let b = mk("b", 10, 12);
        let c = mk("c", 14, 15);
        let placed = layout_day_events(&[&a, &b, &c], day);
        assert_eq!(placed.len(), 3);
        // `a` and `b` overlap -> 2 columns, slots 0 and 1.
        assert_eq!(placed[0].cols, 2);
        assert_eq!(placed[1].cols, 2);
        assert_ne!(placed[0].col, placed[1].col);
        assert!((placed[0].top - 9. * HOUR_HEIGHT).abs() < 1.);
        assert!((placed[0].height - 2. * HOUR_HEIGHT).abs() < 1.);
        // `c` is alone -> full width (1 column).
        assert_eq!((placed[2].col, placed[2].cols), (0, 1));
        assert!((placed[2].top - 14. * HOUR_HEIGHT).abs() < 1.);
    }

    fn local(day: NaiveDate, h: u32, m: u32) -> i64 {
        Local
            .from_local_datetime(&day.and_hms_opt(h, m, 0).unwrap())
            .earliest()
            .unwrap()
            .timestamp()
    }

    #[test]
    fn dragged_events_keep_their_length_and_snap_to_quarters() {
        let day = NaiveDate::from_ymd_opt(2027, 3, 10).unwrap();
        let drag = |resize: bool, grab: f32| EventDrag {
            key: 1,
            uid: "e".into(),
            occurrence: None,
            start: local(day, 9, 0),
            end: local(day, 10, 30),
            all_day: false,
            resize,
            from_day: day,
            top: local(day, 9, 0),
            grab: Rc::new(std::cell::Cell::new(grab)),
            label: String::new(),
        };
        // Taken half an hour into it, dropped with the pointer at 14:07
        // the next day: it starts at 13:30 (13:37, snapped), as long.
        let next = day + Days::days(1);
        let y = (14. + 7. / 60.) * HOUR_HEIGHT;
        assert_eq!(
            dragged_to(&drag(false, HOUR_HEIGHT / 2.), next, y),
            (local(next, 13, 30), local(next, 15, 0))
        );
        // Its end to 12:52, snapped to 12:45; never before a quarter after
        // its start.
        let y = (12. + 52. / 60.) * HOUR_HEIGHT;
        assert_eq!(
            dragged_to(&drag(true, 0.), day, y),
            (local(day, 9, 0), local(day, 12, 45))
        );
        assert_eq!(
            dragged_to(&drag(true, 0.), day, 2. * HOUR_HEIGHT),
            (local(day, 9, 0), local(day, 9, 15))
        );
        // Moved by days: the same time of day, all-day events by dates.
        assert_eq!(
            shift_days(local(day, 9, 0), 3, false),
            local(day + Days::days(3), 9, 0)
        );
        assert_eq!(
            shift_days(1_800_000_000, -2, true),
            1_800_000_000 - 2 * 86_400
        );
    }
}
