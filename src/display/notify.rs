//! System notifications for new mail. Failures are ignored: a missing or
//! disabled notification service must never interrupt mail. Android's go
//! through the app's Java side (`android::notify`), iOS's through its Swift
//! side (`ios::notify`, UserNotifications); elsewhere notify-rust's.
//!
//! Tapping one opens what it tells of (its `Target`): the message in its
//! mailbox, or the mailbox. The tap reaches `clicked`, and the window takes
//! it with `take_clicked` (see `MailApp::open_notified`).
//!
//! New mail's notifications have buttons (Linux, Windows, macOS, Android, iOS):
//! Mark as Read, Archive, Delete and Reply for one message; Mark All as
//! Read, Archive All and Delete All for several. A button reaches `quick`;
//! the window acts on it (`MailApp::quick_action`), or, while there is no
//! window, the background process or Android's service does (`Background`).

use crate::manage::{
    backend::{Backend, Change, calendar::reminders::ReminderRef},
    model::{Folder, Mailbox},
};
use serde::{Deserialize, Serialize};
use std::sync::{Arc, Mutex};

/// Where tapping a notification goes.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Target {
    /// The account's id.
    pub account: String,
    pub mailbox: Mailbox,
    /// The message to open: its id, or its Message-ID.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    /// Every message announced (several new messages): what the buttons
    /// act on. Empty when it's `message` alone.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub messages: Vec<String>,
    /// A button pressed, where the press travels with the target: Reply,
    /// which opens Picacho (Android's activity, or the window the
    /// background process starts) with a reply.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub action: Option<String>,
    /// A calendar reminder's video meeting (`Event::meeting`'s link), which
    /// its Join Meeting button opens.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub join: Option<String>,
    /// A notice's web page (Proton's `open_url` push), which tapping it
    /// opens in the browser.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub link: Option<String>,
    /// A calendar reminder's reminder: what its Dismiss and Snooze
    /// buttons, and tapping it, dismiss or snooze (RFC 9074).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reminder: Option<ReminderRef>,
}

impl Target {
    fn new(account: &str, folder: Folder, message: Option<&str>) -> Self {
        Self {
            account: account.to_owned(),
            mailbox: folder.into(),
            message: message.filter(|m| !m.is_empty()).map(str::to_owned),
            messages: Vec::new(),
            action: None,
            join: None,
            link: None,
            reminder: None,
        }
    }
    /// Where a calendar reminder's notification goes: no account or
    /// message, only what was reminded of (as `Target::action`), and
    /// which reminder it is.
    fn reminder(reminded: &Reminded, reminder: Option<&ReminderRef>) -> Self {
        Self {
            account: String::new(),
            mailbox: Folder::Inbox.into(),
            message: None,
            messages: Vec::new(),
            action: Some(reminded.action()),
            join: None,
            link: None,
            reminder: reminder.filter(|r| r.valid()).cloned(),
        }
    }
    /// The reminder its buttons act on, if it still names one as Picacho
    /// makes them: targets come back from the platform's side.
    pub fn reminder_ref(&self) -> Option<&ReminderRef> {
        self.reminder.as_ref().filter(|r| r.valid())
    }
    /// The meeting a Join Meeting button opens, if it still may be
    /// opened (`meeting::joinable`): targets come back from the platform's
    /// side.
    pub fn meeting(&self) -> Option<String> {
        self.join
            .as_deref()
            .and_then(crate::sync::ical::meeting::joinable)
    }
    /// The web page tapping it opens, if it still may be (`safe_link`):
    /// targets come back from the platform's side.
    pub fn page(&self) -> Option<String> {
        self.link.as_deref().and_then(safe_link)
    }
    /// Whether it's a keep-in-touch reminder's, which opens Contacts'
    /// Keep in Touch list.
    pub fn keeps_in_touch(&self) -> bool {
        self.action.as_deref() == Some(KEEP_IN_TOUCH)
    }
    /// What a reminder's notification tells of, if it's one.
    pub fn reminded(&self) -> Option<Reminded> {
        self.action.as_deref().and_then(Reminded::from_action)
    }
    /// Whether all it asks is to be opened (or replied to): what anyone who
    /// can start Picacho may ask of the window (`launch::request`), unlike
    /// the buttons that change mail.
    pub fn opens_only(&self) -> bool {
        match self.action.as_deref() {
            None | Some("reply") => true,
            Some(action) => {
                action == KEEP_IN_TOUCH
                    || Reminded::from_action(action).is_some()
                    || crate::manage::summarize::digest::DigestId::from_action(action).is_some()
            }
        }
    }
    /// The messages a button acts on: every one announced, or the one.
    pub fn message_ids(&self) -> Vec<String> {
        if self.messages.is_empty() {
            self.message.iter().cloned().collect()
        } else {
            self.messages.clone()
        }
    }
}

/// The most messages a notification's buttons act on: more are left as
/// they are (and the notification says how many arrived).
const MOST_MESSAGES: usize = 50;

/// What a calendar reminder told of, which tapping its notification opens:
/// an event on its day (one repeat of a repeating one), or a task.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reminded {
    Event {
        uid: String,
        /// The day it's on, as the calendar shows it: its date for an
        /// all-day event, this computer's for one at a time.
        day: chrono::NaiveDate,
        /// For one repeat of a repeating event, its original start
        /// (RECURRENCE-ID), as the calendar opens it (`Action::EditEvent`).
        occurrence: Option<i64>,
    },
    Task {
        uid: String,
    },
}

/// A reminder's target action naming an event: `event:<day>|<repeat>|<uid>`.
const EVENT_ACTION: &str = "event";
/// A reminder's target action naming a task: `task:<uid>`.
const TASK_ACTION: &str = "task";
/// The longest UID a reminder's target carries: calendars' are far
/// shorter, and a target must fit a launch request (`launch::MAX_REQUEST`).
const MOST_UID: usize = 1024;

impl Reminded {
    /// As a notification's target names it (`Target::action`).
    pub fn action(&self) -> String {
        match self {
            Reminded::Event {
                uid,
                day,
                occurrence,
            } => format!(
                "{EVENT_ACTION}:{}|{}|{uid}",
                day.format("%Y-%m-%d"),
                occurrence.map(|o| o.to_string()).unwrap_or_default()
            ),
            Reminded::Task { uid } => format!("{TASK_ACTION}:{uid}"),
        }
    }

    /// What `action` (`action`'s) names, if it names a reminder's event or
    /// task. Targets come back from the platform's side (and, through the
    /// background process, from a file anyone running as the person could
    /// write), so anything unexpected names nothing.
    pub fn from_action(action: &str) -> Option<Reminded> {
        let uid_ok = |uid: &str| {
            !uid.is_empty() && uid.len() <= MOST_UID && !uid.chars().any(char::is_control)
        };
        if let Some(uid) = action
            .strip_prefix(TASK_ACTION)
            .and_then(|r| r.strip_prefix(':'))
        {
            return uid_ok(uid).then(|| Reminded::Task {
                uid: uid.to_owned(),
            });
        }
        let rest = action.strip_prefix(EVENT_ACTION)?.strip_prefix(':')?;
        let mut parts = rest.splitn(3, '|');
        let day = parts.next()?;
        // Exactly as written: chrono's parser takes more than `action` makes.
        if day.len() != 10 {
            return None;
        }
        let day = chrono::NaiveDate::parse_from_str(day, "%Y-%m-%d").ok()?;
        let occurrence = match parts.next()? {
            "" => None,
            o if o.len() <= 20 && o.bytes().all(|b| b.is_ascii_digit() || b == b'-') => {
                Some(o.parse::<i64>().ok()?)
            }
            _ => return None,
        };
        let uid = parts.next()?;
        uid_ok(uid).then(|| Reminded::Event {
            uid: uid.to_owned(),
            day,
            occurrence,
        })
    }

    fn uid(&self) -> &str {
        match self {
            Reminded::Event { uid, .. } | Reminded::Task { uid } => uid,
        }
    }
}

/// A reminder's Join Meeting button's key.
pub const JOIN: &str = "join";
/// A reminder's Dismiss button's key.
pub const DISMISS: &str = "dismiss";
/// A reminder's Snooze button's key: `SNOOZE_MINUTES` more.
pub const SNOOZE: &str = "snooze";
pub const SNOOZE_MINUTES: i64 = 10;

/// Whether `action` is a reminder's Dismiss or Snooze.
pub fn is_reminder_action(action: &str) -> bool {
    action == DISMISS || action == SNOOZE
}

/// Dismisses or snoozes (`action`) the reminder `target` tells of, here
/// and where its calendar keeps that (`Backend::dismiss_reminder`). Not
/// for a button pressed while the lock is on (`locked`).
pub fn act_on_reminder(backend: &Backend, target: &Target, action: &str) -> anyhow::Result<()> {
    let Some(r) = target.reminder_ref() else {
        return Ok(());
    };
    match action {
        DISMISS => backend.dismiss_reminder(r),
        SNOOZE => backend.snooze_reminder(r, chrono::Utc::now().timestamp() + SNOOZE_MINUTES * 60),
        _ => Ok(()),
    }
}
/// A keep-in-touch reminder's target action.
const KEEP_IN_TOUCH: &str = "keep-in-touch";

/// What a button other than Reply changes.
pub fn quick_change(action: &str) -> Option<Change> {
    Some(match action {
        "read" => Change::Read(true),
        "archive" => Change::Move(Folder::Archive),
        "trash" => Change::Move(Folder::Trash),
        _ => return None,
    })
}

/// Acting on taps and buttons while no window is there to: the background
/// process's, or Android's service's. `open` starts the window with a
/// target to open, or a reply to write (`Target::action`); without it
/// (Android, whose taps open the activity themselves) they're kept for
/// the window.
pub struct Background {
    pub backend: Arc<Backend>,
    pub open: Option<Box<dyn Fn(Target) + Send + Sync>>,
}

/// Whether taps go to the background's `open` rather than wait for a
/// window.
fn opens_in_background() -> bool {
    !window_listening()
        && BACKGROUND
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .as_ref()
            .is_some_and(|b| b.open.is_some())
}
static BACKGROUND: Mutex<Option<Background>> = Mutex::new(None);

/// Taps and buttons go to `background` while no window takes them. Ones
/// that came before it (a button that started Android's service) are
/// acted on now.
pub fn set_background(background: Background) {
    // Under BACKGROUND's lock, as `in_background` keeps them: none is
    // kept after this has looked.
    let pending = {
        let mut b = BACKGROUND.lock().unwrap_or_else(|e| e.into_inner());
        *b = Some(background);
        if window_listening() {
            Vec::new()
        } else {
            take_quick()
        }
    };
    for (target, action) in pending {
        in_background(target, &action);
    }
}

/// Whether a window takes taps and buttons now.
pub(crate) fn window_listening() -> bool {
    WAKE.lock()
        .unwrap_or_else(|e| e.into_inner())
        .as_ref()
        .is_some_and(|w| !w.is_closed())
}

/// A tap or button with no window to take it: Reply and taps open one;
/// the others change the messages here and on the server.
fn in_background(target: Target, action: &str) {
    // A button of a notification shown before the lock went on (or mail
    // was hidden) just opens Picacho, behind its lock.
    let action = if crate::manage::applock::quick_actions() {
        action
    } else {
        "default"
    };
    let background = BACKGROUND.lock().unwrap_or_else(|e| e.into_inner());
    let Some(b) = background.as_ref() else {
        // Nothing yet to act with: kept for the window, or for
        // `set_background`.
        QUICK
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .push((target, action.to_owned()));
        return;
    };
    // A reminder's Dismiss or Snooze: acted on here, unless the lock is
    // on (it then opens Picacho, as below).
    if is_reminder_action(action) && !locked(&b.backend) {
        let backend = b.backend.clone();
        drop(background);
        let action = action.to_owned();
        crate::sys::thread::spawn(move || {
            if let Err(e) = act_on_reminder(&backend, &target, &action) {
                eprintln!("Picacho: a reminder's button couldn't act: {e:#}");
            }
        });
        return;
    }
    // With the app lock on, a button that changes mail does nothing
    // here: it opens Picacho, which acts once unlocked (`quick_action`).
    let change = quick_change(action).filter(|_| !locked(&b.backend));
    let Some(change) = change else {
        let mut target = target;
        if action != "default" {
            target.action = Some(action.to_owned());
        }
        match &b.open {
            Some(open) => open(target),
            // Kept for the window: Reply as its target says.
            None => {
                drop(background);
                *CLICKED.lock().unwrap_or_else(|e| e.into_inner()) = Some(target);
            }
        }
        return;
    };
    let backend = b.backend.clone();
    drop(background);
    crate::sys::thread::spawn(move || {
        if let Err(e) = act(&backend, &target, change) {
            eprintln!("Picacho: a notification's button couldn't act: {e:#}");
        }
    });
}

/// Whether the app lock is on: a notification's buttons then change
/// nothing without Picacho being unlocked first.
pub fn locked(backend: &Backend) -> bool {
    crate::manage::applock::LockSettings::load(&backend.store).enabled()
}

/// Makes `change` to the messages `target` announced, as the window does.
/// Not for a button pressed while the lock is on (`locked`), unless the
/// window was unlocked since.
pub fn act(backend: &Backend, target: &Target, change: Change) -> anyhow::Result<()> {
    let store = &backend.store;
    let a = store
        .accounts()?
        .into_iter()
        .find(|a| a.id == target.account)
        .ok_or_else(|| anyhow::anyhow!(t!("notify-the-account-is-gone")))?;
    let mails: Vec<_> = target
        .message_ids()
        .iter()
        .filter_map(|id| {
            store
                .message(id)
                .ok()
                .flatten()
                .or_else(|| store.by_message_id(id).ok().flatten())
        })
        .filter(|m| m.account == a.id)
        .collect();
    if mails.is_empty() {
        return Ok(());
    }
    let result = backend.change_many(&a, &mails, change);
    if result.is_ok() {
        crate::manage::widgets::publish_soon(backend.store.clone());
    }
    result
}

/// The notification tapped last, until the window takes it.
static CLICKED: Mutex<Option<Target>> = Mutex::new(None);
/// Tells the window a notification was tapped.
static WAKE: Mutex<Option<futures::channel::mpsc::UnboundedSender<()>>> = Mutex::new(None);

/// A notification was tapped: `target` is what it showed (as `Target`'s
/// JSON, from the platform's side). Kept until the window takes it, so a
/// tap that opens the app is followed once its window is up.
pub fn clicked(target: &str) {
    let Ok(target) = serde_json::from_str::<Target>(target) else {
        return;
    };
    // No window: the background process opens one with it.
    if opens_in_background() {
        in_background(target, "default");
        return;
    }
    *CLICKED.lock().unwrap_or_else(|e| e.into_inner()) = Some(target);
    if let Some(wake) = WAKE.lock().unwrap_or_else(|e| e.into_inner()).as_ref() {
        let _ = wake.unbounded_send(());
    }
}

/// Mail a push told of was fetched and cached (`MailApp::on_arrival`), by
/// account id.
static ARRIVED: Mutex<Option<futures::channel::mpsc::UnboundedSender<String>>> = Mutex::new(None);

/// Tells the window that mail a push announced is now in the cache, so its
/// list shows it before the next check.
pub fn arrived(account: &str) {
    if let Some(arrived) = ARRIVED.lock().unwrap_or_else(|e| e.into_inner()).as_ref() {
        let _ = arrived.unbounded_send(account.to_owned());
    }
}

/// Arrivals from now on (`arrived`), for the window. A window opened later
/// takes them over.
pub fn arrivals() -> futures::channel::mpsc::UnboundedReceiver<String> {
    let (sender, receiver) = futures::channel::mpsc::unbounded();
    *ARRIVED.lock().unwrap_or_else(|e| e.into_inner()) = Some(sender);
    receiver
}

/// Buttons a new message's notification offers: their action keys and
/// labels, for one message and for several.
fn quick_one() -> [(&'static str, &'static str); 4] {
    [
        ("read", t!("notify-mark-as-read")),
        ("archive", t!("notify-archive")),
        ("trash", t!("notify-delete")),
        ("reply", t!("notify-reply")),
    ]
}
fn quick_several() -> [(&'static str, &'static str); 3] {
    [
        ("read", t!("notify-mark-all-as-read")),
        ("archive", t!("notify-archive-all")),
        ("trash", t!("notify-delete-all")),
    ]
}
/// iOS's notification categories: each names the buttons its
/// notifications have (registered once, `ios::register_categories`).
#[cfg(target_os = "ios")]
pub fn categories() -> [(&'static str, Vec<(&'static str, &'static str)>); 5] {
    [
        (CATEGORY_ONE, quick_one().to_vec()),
        (CATEGORY_SEVERAL, quick_several().to_vec()),
        (CATEGORY_MEETING, join_button().to_vec()),
        (CATEGORY_REMINDER, reminder_buttons().to_vec()),
        (
            CATEGORY_REMINDER_MEETING,
            join_button()
                .into_iter()
                .chain(reminder_buttons())
                .collect(),
        ),
    ]
}
/// A reminder's button for its video meeting.
fn join_button() -> [(&'static str, &'static str); 1] {
    [(JOIN, t!("notify-join-meeting"))]
}
/// A reminder's buttons for dismissing and snoozing it.
fn reminder_buttons() -> [(&'static str, &'static str); 2] {
    [
        (DISMISS, t!("notify-dismiss")),
        (SNOOZE, t!("notify-snooze-minutes")),
    ]
}
#[cfg(target_os = "ios")]
const CATEGORY_ONE: &str = "mail-one";
#[cfg(target_os = "ios")]
const CATEGORY_SEVERAL: &str = "mail-several";
#[cfg(target_os = "ios")]
const CATEGORY_MEETING: &str = "reminder-meeting";
#[cfg(target_os = "ios")]
const CATEGORY_REMINDER: &str = "reminder";
#[cfg(target_os = "ios")]
const CATEGORY_REMINDER_MEETING: &str = "reminder-meeting-dismiss";
/// The category of a notification with `buttons`: none without any.
#[cfg(any(target_os = "ios", test))]
fn category(buttons: &[(&str, &str)]) -> &'static str {
    let reminder = buttons.iter().any(|(k, _)| is_reminder_action(k));
    let join = buttons.iter().any(|(k, _)| *k == JOIN);
    if buttons.is_empty() {
        ""
    } else if join && reminder {
        "reminder-meeting-dismiss"
    } else if join {
        "reminder-meeting"
    } else if reminder {
        "reminder"
    } else if buttons.iter().any(|(k, _)| *k == "reply") {
        "mail-one"
    } else {
        "mail-several"
    }
}
/// Whether `action` is one of the buttons.
#[cfg_attr(
    not(any(
        target_os = "linux",
        target_os = "freebsd",
        windows,
        target_os = "macos"
    )),
    allow(dead_code)
)]
fn is_quick(action: &str) -> bool {
    quick_one().iter().any(|(k, _)| *k == action)
}
/// Notification buttons pressed, until the window takes them: the
/// notification's target and the button's key.
static QUICK: Mutex<Vec<(Target, String)>> = Mutex::new(Vec::new());

/// A button on a notification was pressed (`target` as `Target`'s JSON):
/// the window acts on it, or the background process or service does.
pub fn quick(target: &str, action: &str) {
    let Ok(target) = serde_json::from_str::<Target>(target) else {
        return;
    };
    if !window_listening() {
        in_background(target, action);
        return;
    }
    QUICK
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .push((target, action.to_owned()));
    if let Some(wake) = WAKE.lock().unwrap_or_else(|e| e.into_inner()).as_ref() {
        let _ = wake.unbounded_send(());
    }
}

/// Notification buttons pressed that the window hasn't acted on.
pub fn take_quick() -> Vec<(Target, String)> {
    std::mem::take(&mut *QUICK.lock().unwrap_or_else(|e| e.into_inner()))
}

/// The notification tapped last, if the window hasn't taken it.
pub fn take_clicked() -> Option<Target> {
    CLICKED.lock().unwrap_or_else(|e| e.into_inner()).take()
}

/// Taps from now on, for the window to `take_clicked`. A window opened
/// later takes them over; the earlier one's stream then ends.
pub fn clicks() -> futures::channel::mpsc::UnboundedReceiver<()> {
    let (sender, receiver) = futures::channel::mpsc::unbounded();
    *WAKE.lock().unwrap_or_else(|e| e.into_inner()) = Some(sender);
    receiver
}

/// Announces new messages in one account. `latest` is (sender, subject),
/// and `message` the latest's id, which tapping opens; `messages` are all
/// of them, which its buttons act on.
pub fn new_mail(
    account: &str,
    account_id: &str,
    message: &str,
    messages: &[&str],
    latest: (&str, &str),
    count: usize,
) {
    new_mail_pictured(account, account_id, message, messages, latest, count, None);
}

/// `new_mail`, with the latest's sender's picture (a PNG) where it's known.
pub fn new_mail_pictured(
    account: &str,
    account_id: &str,
    message: &str,
    messages: &[&str],
    latest: (&str, &str),
    count: usize,
    picture: Option<std::path::PathBuf>,
) {
    // On iOS the window and a background refresh (`ios::background`) may
    // both find the same new mail; it's announced once.
    #[cfg(target_os = "ios")]
    if !first_announcement(messages) {
        return;
    }
    let note = new_mail_note(account, account_id, message, messages, latest, count);
    // Hiding mail outside Picacho: not who sent it either.
    let picture = picture.filter(|_| !crate::manage::applock::hiding());
    show_with(
        note.key,
        note.title,
        account.to_owned(),
        note.body,
        Some(note.target),
        &note.buttons,
        picture,
    );
}

/// What a new-mail notification says, where it goes and its buttons
/// (`new_mail`).
pub struct MailNote {
    /// One with the same key replaces it: one an account.
    pub key: String,
    pub title: String,
    pub body: String,
    pub target: Target,
    pub buttons: Vec<(&'static str, &'static str)>,
}

impl MailNote {
    /// Its buttons' category on iOS (`categories`).
    #[cfg(any(target_os = "ios", test))]
    pub fn category(&self) -> &'static str {
        category(&self.buttons)
    }
}

/// `new_mail`'s notification, made without showing it: also for one
/// scheduled ahead (iOS's at a delivery time, `delivery::plan_next`).
pub fn new_mail_note(
    account: &str,
    account_id: &str,
    message: &str,
    messages: &[&str],
    latest: (&str, &str),
    count: usize,
) -> MailNote {
    // Settings → Privacy → Hide mail outside Picacho: how many, not who or what.
    let (title, body) = if crate::manage::applock::hiding() {
        (t!("notify-new-messages", count = count), String::new())
    } else if count == 1 {
        (latest.0.to_owned(), latest.1.to_owned())
    } else {
        (
            t!("notify-new-messages", count = count),
            format!("{} — {}", latest.0, latest.1),
        )
    };
    // A newer announcement for the account replaces the last (Android).
    let mut target = Target::new(account_id, Folder::Inbox, Some(message));
    if messages.len() > 1 {
        target.messages = messages
            .iter()
            .take(MOST_MESSAGES)
            .map(|m| (*m).to_owned())
            .collect();
    }
    // Hiding mail outside Picacho, or the app lock on: no buttons to
    // archive, delete or answer mail unseen, from a locked phone's lock
    // screen or a computer's notification center, past the app lock.
    let buttons: Vec<(&'static str, &'static str)> = if !crate::manage::applock::quick_actions() {
        Vec::new()
    } else if messages.len() > 1 {
        quick_several().to_vec()
    } else {
        quick_one().to_vec()
    };
    MailNote {
        key: format!("mail:{account}"),
        title,
        body,
        target,
        buttons,
    }
}

/// Messages announced lately, oldest first (iOS).
#[cfg(any(target_os = "ios", test))]
static ANNOUNCED: Mutex<std::collections::VecDeque<String>> =
    Mutex::new(std::collections::VecDeque::new());
/// How many announced messages are remembered.
#[cfg(any(target_os = "ios", test))]
const REMEMBERED: usize = 500;

/// Whether any of `messages` is announced for the first time; all are
/// remembered as announced.
#[cfg(any(target_os = "ios", test))]
fn first_announcement(messages: &[&str]) -> bool {
    let mut announced = ANNOUNCED.lock().unwrap_or_else(|e| e.into_inner());
    let mut new = false;
    for m in messages.iter().filter(|m| !m.is_empty()) {
        if !announced.iter().any(|a| a == m) {
            new = true;
            announced.push_back((*m).to_owned());
        }
    }
    while announced.len() > REMEMBERED {
        announced.pop_front();
    }
    // A notification without message ids can't be told apart: shown.
    new || messages.iter().all(|m| m.is_empty())
}

/// Shows what the background monitor has to tell (see
/// `manage::background`).
pub fn announce(announcement: crate::manage::background::Announcement<'_>) {
    use crate::manage::background::Announcement::*;
    match announcement {
        NewMail {
            account,
            account_id,
            message,
            messages,
            sender,
            subject,
            count,
        } => new_mail(
            account,
            account_id,
            message,
            messages,
            (sender, subject),
            count,
        ),
        BackFromSnooze {
            account,
            account_id,
            message_id,
            sender,
            subject,
            count,
        } => {
            let hiding = crate::manage::applock::hiding();
            let body = if count == 1 && hiding {
                t!("notify-a-snoozed-message-is-back-in").to_owned()
            } else if count == 1 {
                format!("{sender} — {}", or_untitled(subject))
            } else {
                t!("notify-snoozed-messages-are-back-in-the", count = count)
            };
            show(
                format!("snooze:{account}"),
                t!("notify-back-from-snooze").to_owned(),
                account.to_owned(),
                body,
                // One message opens; several, the inbox they're back in.
                Some(Target::new(
                    account_id,
                    Folder::Inbox,
                    (count == 1).then_some(message_id),
                )),
            );
        }
        NoReply {
            account,
            account_id,
            message_id,
            to,
            subject,
            count,
        } => show(
            format!("no-reply:{account}"),
            t!("notify-no-reply-yet").to_owned(),
            account.to_owned(),
            if count > 1 {
                t!("notify-messages-without-a-reply", count = count)
            } else if crate::manage::applock::hiding() {
                t!("notify-a-message-without-a-reply").to_owned()
            } else {
                t!("notify-to", subject = or_untitled(subject), to = to)
            },
            // One message opens, where it is in Sent; several, Sent.
            Some(Target::new(
                account_id,
                Folder::Sent,
                (count == 1).then_some(message_id),
            )),
        ),
        KeepInTouch { name, count } => {
            let body = if count > 1 {
                t!("notify-keep-in-touch-many", count = count)
            } else if crate::manage::applock::hiding() {
                t!("notify-keep-in-touch-someone").to_owned()
            } else {
                t!("notify-keep-in-touch-one", name = name)
            };
            let mut target = Target::new("", Folder::Inbox, None);
            target.action = Some(KEEP_IN_TOUCH.to_owned());
            show(
                "keep-in-touch".to_owned(),
                t!("notify-keep-in-touch").to_owned(),
                t!("notify-contacts").to_owned(),
                body,
                Some(target),
            );
        }
        ScheduledSent {
            account,
            account_id,
            to,
            subject,
            outbox,
        } => show(
            format!("sent:{account}"),
            if outbox {
                t!("notify-outbox-message-sent")
            } else {
                t!("notify-scheduled-message-sent")
            }
            .to_owned(),
            account.to_owned(),
            if crate::manage::applock::hiding() {
                String::new()
            } else {
                t!("notify-to", subject = or_untitled(subject), to = to)
            },
            Some(Target::new(account_id, Folder::Sent, None)),
        ),
        Digest {
            account_id,
            scope,
            day,
            overview,
            count,
            needs_you,
            action,
        } => {
            // Hiding mail outside Picacho, or a digest of encrypted mail:
            // how much it holds, not what.
            let body = match overview {
                Some(text) if !crate::manage::applock::hiding() && !text.trim().is_empty() => {
                    text.to_owned()
                }
                _ if needs_you > 0 => {
                    t!(
                        "notify-digest-ready-needs",
                        count = count,
                        needs = needs_you
                    )
                }
                _ => t!("notify-digest-ready", count = count),
            };
            let mut target = Target::new(account_id, Folder::Inbox, None);
            target.action = Some(action.to_owned());
            show(
                format!("digest:{action}"),
                t!("notify-digest-title", day = day),
                scope.to_owned(),
                body,
                Some(target),
            );
        }
        ScheduledFailed {
            account,
            account_id,
            draft,
            subject,
            error,
            outbox,
        } => show(
            format!("unsent:{draft}"),
            if outbox {
                t!("notify-an-outbox-message-wasnt-sent")
            } else {
                t!("notify-a-scheduled-message-wasnt-sent")
            }
            .to_owned(),
            account.to_owned(),
            if crate::manage::applock::hiding() && outbox {
                t!("notify-its-in-the-outbox").to_owned()
            } else if crate::manage::applock::hiding() {
                t!("notify-its-in-drafts").to_owned()
            } else if outbox {
                t!(
                    "notify-its-in-the-outbox-2",
                    subject = or_untitled(subject),
                    error = error
                )
            } else {
                t!(
                    "notify-its-in-drafts-2",
                    subject = or_untitled(subject),
                    error = error
                )
            },
            account_id.map(|id| Target::new(id, Folder::Drafts, None)),
        ),
    }
}

fn or_untitled(subject: &str) -> &str {
    if subject.trim().is_empty() {
        t!("notify-no-subject")
    } else {
        subject
    }
}

/// Shows a notice from the mail provider itself (the messages Proton
/// sends its apps' users), titled as the provider sent it. Tapping it
/// opens the account's inbox.
pub fn account_notice(account: &str, account_id: &str, title: &str, body: &str) {
    account_notice_at(account, account_id, title, body, None);
}

/// The longest web page a notice opens.
const MAX_LINK: usize = 2048;

/// `link` where a notification may open it: an absolute HTTPS address with
/// a host, no user name or password in it, at most `MAX_LINK` long.
pub fn safe_link(link: &str) -> Option<String> {
    let link = link.trim();
    if link.len() > MAX_LINK {
        return None;
    }
    let url = url::Url::parse(link).ok()?;
    (url.scheme() == "https"
        && url.host_str().is_some_and(|h| !h.is_empty())
        && url.username().is_empty()
        && url.password().is_none())
    .then(|| url.to_string())
}

/// `account_notice`, opening `link` (a web page) when tapped, where it is
/// one a notification may open (`safe_link`); otherwise the inbox. Not
/// while mail is hidden outside Picacho: the page would open past the lock.
pub fn account_notice_at(
    account: &str,
    account_id: &str,
    title: &str,
    body: &str,
    link: Option<&str>,
) {
    let mut target = Target::new(account_id, Folder::Inbox, None);
    target.link = link.and_then(safe_link);
    show(
        format!("notice:{account}:{title}"),
        title.to_owned(),
        account.to_owned(),
        body.to_owned(),
        Some(target),
    );
}

/// Mail can't be checked in the background: the database's key waits for
/// a security key (`vault_keys`), which only Picacho's window can ask for.
pub fn waiting_for_security_key() {
    show(
        "security-key-locked".to_owned(),
        t!("notify-picacho-is-locked-with-a-security-key").to_owned(),
        String::new(),
        t!("notify-open-picacho-and-unlock-it").to_owned(),
        None,
    );
}

/// A calendar reminder: the event's (or task's) title, and when and where.
/// Tapping it opens what it reminds of (`MailApp::open_reminded`); its
/// Join Meeting button, where it has a video meeting (`meeting`, its
/// link), opens that.
pub fn reminder(
    reminded: &Reminded,
    reminder: Option<&ReminderRef>,
    title: &str,
    body: &str,
    meeting: Option<&str>,
) {
    let hiding = crate::manage::applock::hiding();
    // A UID too long to carry back (no calendar writes one) still shows,
    // as notifications without a target do.
    let mut target = Target::reminder(reminded, reminder);
    // Not while mail is hidden outside Picacho (the link says what the
    // notification doesn't), nor while the app lock is on: the meeting's
    // link (often with its passcode) would open past it, as no button
    // acts on mail then (`applock::quick_actions`).
    target.join = meeting
        .filter(|_| !hiding && crate::manage::applock::quick_actions())
        .and_then(crate::sync::ical::meeting::joinable);
    // Dismiss and Snooze, as the mail's buttons, not past the app lock.
    let mut buttons: Vec<(&str, &str)> = Vec::new();
    if target.join.is_some() {
        buttons.extend(join_button());
    }
    if target.reminder.is_some() && crate::manage::applock::quick_actions() {
        buttons.extend(reminder_buttons());
    }
    let target = target.reminded().is_some().then_some(target);
    show_with(
        reminder_key(reminded.uid()),
        if hiding {
            t!("notify-upcoming-event").to_owned()
        } else {
            title.to_owned()
        },
        t!("notify-calendar").to_owned(),
        if hiding {
            String::new()
        } else {
            body.to_owned()
        },
        target,
        &buttons,
        None,
    );
}

/// `key` names the notification where the system can replace one;
/// `target` is where tapping it goes.
fn show(key: String, title: String, account: String, body: String, target: Option<Target>) {
    show_with(key, title, account, body, target, &[], None);
}

/// As `show`, with `buttons` (action keys and labels) for acting on the
/// messages it tells of.
fn show_with(
    key: String,
    title: String,
    account: String,
    body: String,
    target: Option<Target>,
    buttons: &[(&'static str, &'static str)],
    picture: Option<std::path::PathBuf>,
) {
    let buttons: Vec<(&'static str, &'static str)> = if target.is_some() {
        buttons.to_vec()
    } else {
        Vec::new()
    };
    // Its account's sound, or the default one (Settings → Inbox Control);
    // phones leave sounds to the system's settings for the app.
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    let sound = crate::manage::sounds::for_account(target.as_ref().map(|t| t.account.as_str()));
    // Android's buttons each carry their own target: Reply opens the app
    // with it, the others reach the service (`Native.quick`).
    #[cfg(target_os = "android")]
    let actions: String = target
        .as_ref()
        .map(|t| {
            buttons
                .iter()
                .filter_map(|(key, label)| {
                    // Join Meeting opens the link itself (`Notifier.java`).
                    if *key == JOIN {
                        return Some(format!("{key}\t{label}\t{}", t.meeting()?));
                    }
                    let mut t = t.clone();
                    t.action = Some((*key).to_owned());
                    Some(format!(
                        "{key}\t{label}\t{}",
                        serde_json::to_string(&t).ok()?
                    ))
                })
                .collect::<Vec<_>>()
                .join("\n")
        })
        .unwrap_or_default();
    let target = target
        .and_then(|t| serde_json::to_string(&t).ok())
        .unwrap_or_default();
    // Phones' notifications show the app's icon alone.
    #[cfg(any(target_os = "android", target_os = "ios"))]
    let _ = picture;
    #[cfg(target_os = "android")]
    {
        let _ = buttons;
        crate::sys::thread::spawn(move || {
            crate::android::notify(&key, &title, &body, &account, &target, &actions)
        });
    }
    // iOS's buttons come from the notification's category (`categories`);
    // a press reaches `ios::notification_action` with the target.
    #[cfg(target_os = "ios")]
    {
        let category = if target.is_empty() {
            ""
        } else {
            category(&buttons)
        };
        crate::ios::notify(&key, &title, &account, &body, &target, category);
    }
    // The browser's notifications, when the page was allowed to show them.
    #[cfg(target_family = "wasm")]
    {
        let _ = (key, account, target, buttons);
        crate::web::notify(&title, &body);
    }
    #[cfg(not(any(target_os = "android", target_os = "ios", target_family = "wasm")))]
    crate::sys::thread::spawn(move || {
        // Picacho's own sounds play as the notification shows, silently.
        crate::manage::sounds::play(&sound, false);
        let system_sound = sound == crate::manage::sounds::Sound::System;
        // A notification waiting for a click holds no thread here: its
        // click and buttons call back as they come (see each module), so
        // any number wait at once.
        #[cfg(any(target_os = "linux", target_os = "freebsd"))]
        {
            // Clicking the notification is its default action.
            let mut actions = vec![("default", t!("notify-open"))];
            actions.extend(buttons.iter().copied());
            let shown = xdg::show(
                xdg::Note {
                    app_name: "Picacho",
                    // The icon installed with the desktop entry; see `desktop`.
                    icon: super::desktop::APP_ID,
                    summary: &title,
                    body: &body,
                    // The freedesktop sound theme's for new mail; servers
                    // without sounds pass over it. Otherwise asked to keep quiet.
                    sound: if system_sound {
                        xdg::Sound::Named("message-new-email")
                    } else {
                        xdg::Sound::Silent
                    },
                    actions: &actions,
                    target,
                    image: picture.as_deref(),
                },
                respond,
            );
            // Its id, to take it back by its key (`withdraw`).
            if let Ok(id) = shown {
                let mut ids = XDG_SHOWN.lock().unwrap_or_else(|e| e.into_inner());
                ids.retain(|(k, _)| *k != key);
                ids.push_back((key.clone(), id));
                while ids.len() > MOST_SHOWN {
                    ids.pop_front();
                }
            }
            // The specification has no subtitle: the account isn't shown.
            let _ = account;
        }
        // Shown as Picacho's (its name and icon), not PowerShell's, the
        // default for apps without one; see `windows::set_app_identity`.
        #[cfg(windows)]
        let _ = toast::show(
            toast::Note {
                app_id: super::windows::APP_ID,
                key: &key,
                title: &title,
                subtitle: &account,
                body: &body,
                // A toast without a sound named is silent; "Default" is the
                // system's notification sound.
                sound: system_sound.then_some("Default"),
                buttons: &buttons,
                target,
                image: picture.as_deref(),
            },
            respond,
        );
        #[cfg(target_os = "macos")]
        let _ = macos::show(
            macos::Note {
                key: &key,
                title: &title,
                subtitle: &account,
                body: &body,
                sound: system_sound,
                buttons: &buttons,
                target,
                image: picture.as_deref(),
            },
            respond,
        );
        #[cfg(not(any(
            target_os = "linux",
            target_os = "freebsd",
            windows,
            target_os = "macos"
        )))]
        let _ = (
            key,
            title,
            account,
            body,
            target,
            buttons,
            system_sound,
            picture,
        );
    });
}

/// The notifications shown lately on Linux and FreeBSD: (key, the id its
/// server gave it), oldest first, to take one back by its key.
#[cfg(any(target_os = "linux", target_os = "freebsd"))]
static XDG_SHOWN: Mutex<std::collections::VecDeque<(String, u32)>> =
    Mutex::new(std::collections::VecDeque::new());
/// How many are remembered.
#[cfg(any(target_os = "linux", target_os = "freebsd"))]
const MOST_SHOWN: usize = 256;

/// A reminder's notification's key, for event or task `uid`.
fn reminder_key(uid: &str) -> String {
    format!("reminder:{uid}")
}

/// Takes back the reminder of event or task `uid` from the screen and the
/// notification center: dismissed on another device, or gone.
pub fn withdraw_reminder(uid: &str) {
    withdraw(reminder_key(uid));
}

/// Takes back the notification of key `key`, where it's still shown.
fn withdraw(key: String) {
    #[cfg(target_os = "android")]
    crate::sys::thread::spawn(move || crate::android::withdraw(&key));
    #[cfg(target_os = "ios")]
    crate::ios::withdraw(&key);
    #[cfg(any(target_os = "linux", target_os = "freebsd"))]
    {
        let id = {
            let mut ids = XDG_SHOWN.lock().unwrap_or_else(|e| e.into_inner());
            ids.iter()
                .position(|(k, _)| *k == key)
                .and_then(|at| ids.remove(at))
                .map(|(_, id)| id)
        };
        if let Some(id) = id {
            crate::sys::thread::spawn(move || xdg::close(id));
        }
    }
    #[cfg(windows)]
    crate::sys::thread::spawn(move || {
        let _ = toast::withdraw(super::windows::APP_ID, &key);
    });
    #[cfg(target_os = "macos")]
    crate::sys::thread::spawn(move || macos::withdraw(&key));
}

/// A notification's click ("default") or button, with what it acts on
/// (`Target`'s JSON) as shown. Anything else (a server's own action, or
/// one sent by someone other than it) does nothing.
#[cfg(any(
    target_os = "linux",
    target_os = "freebsd",
    windows,
    target_os = "macos"
))]
fn respond(target: &str, action: &str) {
    if action == "default" {
        clicked(target);
    } else if action == JOIN {
        join(target);
    } else if is_quick(action) || is_reminder_action(action) {
        quick(target, action);
    }
}

/// A reminder's Join Meeting pressed (`target` as `Target`'s JSON): its
/// meeting opens in the browser (or the service's app), with or without
/// a window.
#[cfg(any(
    target_os = "linux",
    target_os = "freebsd",
    windows,
    target_os = "macos"
))]
fn join(target: &str) {
    // The lock turned on since it was shown: the reminder opens in the
    // window instead, once it's unlocked.
    if !crate::manage::applock::quick_actions() {
        clicked(target);
        return;
    }
    let Some(url) = serde_json::from_str::<Target>(target)
        .ok()
        .and_then(|t| t.meeting())
    else {
        return;
    };
    if let Err(e) = open::that_detached(&url) {
        eprintln!("Picacho: the meeting couldn't be opened: {e}");
    }
}

/// macOS: becomes the notification center's delegate, before the window
/// opens, so a click on a notification that launched Picacho is heard.
#[cfg(target_os = "macos")]
pub fn install() {
    macos::install(respond);
}

/// macOS's notifications.
#[cfg(target_os = "macos")]
mod macos;
/// Windows' toasts.
#[cfg(windows)]
mod toast;
/// Linux's and FreeBSD's notifications, over D-Bus.
#[cfg(any(target_os = "linux", target_os = "freebsd"))]
mod xdg;

#[cfg(test)]
mod tests {
    use super::*;

    /// A Proton notice opens its page when tapped, only where it's an
    /// HTTPS address without a password in it.
    #[test]
    fn notices_open_only_safe_pages() {
        assert_eq!(
            safe_link(" https://account.proton.me/u/0/mail/security ").as_deref(),
            Some("https://account.proton.me/u/0/mail/security")
        );
        for bad in [
            "http://proton.me/",
            "javascript:alert(1)",
            "https://user:pass@proton.me/",
            "file:///etc/passwd",
            "not a link",
        ] {
            assert_eq!(safe_link(bad), None, "{bad}");
        }
        assert_eq!(
            safe_link(&format!("https://proton.me/{}", "a".repeat(MAX_LINK))),
            None
        );
        let mut target = Target::new("a", Folder::Inbox, None);
        assert_eq!(target.page(), None);
        target.link = Some("https://proton.me/support".into());
        let back: Target = serde_json::from_str(&serde_json::to_string(&target).unwrap()).unwrap();
        assert_eq!(back.page().as_deref(), Some("https://proton.me/support"));
        target.link = Some("ftp://proton.me/".into());
        assert_eq!(target.page(), None, "checked again as it comes back");
    }

    /// A new-mail notification made without showing it (iOS schedules a
    /// delivery's ahead): one an account, naming every message, its
    /// buttons those for several.
    #[test]
    fn new_mail_notes_are_made_without_showing_them() {
        let note = new_mail_note(
            "me@example.com",
            "a",
            "m2",
            &["m2", "m1"],
            ("Shop", "Sale"),
            2,
        );
        assert_eq!(note.key, "mail:me@example.com");
        assert_eq!(note.target.message.as_deref(), Some("m2"));
        assert_eq!(note.target.messages, ["m2", "m1"]);
        assert!(note.body.contains("Shop") || note.body.is_empty());
        assert!(matches!(note.category(), "mail-several" | ""));
        let one = new_mail_note("me@example.com", "a", "m1", &["m1"], ("Ana", "Hi"), 1);
        assert!(one.target.messages.is_empty());
        assert!(matches!(one.category(), "mail-one" | ""));
    }

    #[test]
    fn targets_name_every_message_and_older_ones_still_read() {
        let mut t = Target::new("a", Folder::Inbox, Some("m3"));
        assert_eq!(t.message_ids(), vec!["m3".to_string()]);
        t.messages = vec!["m1".into(), "m2".into(), "m3".into()];
        assert_eq!(t.message_ids().len(), 3);
        t.action = Some("reply".into());
        let json = serde_json::to_string(&t).unwrap();
        assert_eq!(serde_json::from_str::<Target>(&json).unwrap(), t);
        // As a notification shown by an earlier version carries it.
        // Without them it's written as before, and read either way.
        let plain = serde_json::to_string(&Target::new("a", Folder::Inbox, Some("m"))).unwrap();
        assert!(
            !plain.contains("messages") && !plain.contains("action"),
            "{plain}"
        );
        let old: Target = serde_json::from_str(&plain).unwrap();
        assert!(old.messages.is_empty() && old.action.is_none());
        assert_eq!(quick_change("archive"), Some(Change::Move(Folder::Archive)));
        assert_eq!(quick_change("reply"), None);
        assert!(is_quick("trash") && !is_quick("default"));
    }

    #[test]
    fn reminders_name_their_event_or_task_and_nothing_else() {
        let day = chrono::NaiveDate::from_ymd_opt(2026, 12, 2).unwrap();
        for reminded in [
            Reminded::Event {
                uid: "a|b@example.com".into(),
                day,
                occurrence: Some(1_796_000_000),
            },
            Reminded::Event {
                uid: "plain".into(),
                day,
                occurrence: None,
            },
            Reminded::Event {
                uid: "before-1970".into(),
                day,
                occurrence: Some(-86_400),
            },
            Reminded::Task { uid: "t:1".into() },
        ] {
            let target = Target::reminder(&reminded, None);
            assert!(target.opens_only());
            let json = serde_json::to_string(&target).unwrap();
            let back: Target = serde_json::from_str(&json).unwrap();
            assert_eq!(back.reminded(), Some(reminded.clone()));
            assert_eq!(Reminded::from_action(&reminded.action()), Some(reminded));
        }
        let long = format!("task:{}", "u".repeat(MOST_UID + 1));
        for bad in [
            "event:",
            "event:2026-12-02",
            "event:2026-12-02|",
            "event:2026-12-02||",
            "event:2026-12-2||u",
            "event:2026-13-02||u",
            "event:2026-12-02|1.5|u",
            "event:2026-12-02|-|u",
            "event:2026-12-02|99999999999999999999|u",
            "event:2026-12-02||u\nv",
            "events:2026-12-02||u",
            "task:",
            "task:a\u{0}b",
            "tasks:u",
            "reply",
            long.as_str(),
        ] {
            assert_eq!(Reminded::from_action(bad), None, "{bad}");
        }
        // Buttons that change mail are no reminder, and aren't only opens.
        let mut t = Target::new("a", Folder::Inbox, Some("m"));
        t.action = Some("trash".into());
        assert!(t.reminded().is_none() && !t.opens_only());
    }

    #[test]
    fn categories_follow_the_buttons() {
        assert_eq!(category(&quick_one()), "mail-one");
        assert_eq!(category(&quick_several()), "mail-several");
        assert_eq!(category(&join_button()), "reminder-meeting");
        assert_eq!(category(&[]), "");
    }

    #[test]
    fn a_reminders_meeting_travels_with_it_and_only_a_web_link_opens() {
        let reminded = Reminded::Task { uid: "t".into() };
        let mut target = Target::reminder(&reminded, None);
        assert!(!serde_json::to_string(&target).unwrap().contains("join"));
        target.join = Some("https://meet.google.com/abc-defg-hij".into());
        let back: Target = serde_json::from_str(&serde_json::to_string(&target).unwrap()).unwrap();
        assert_eq!(
            back.meeting().as_deref(),
            Some("https://meet.google.com/abc-defg-hij")
        );
        // Still the reminder it was: tapping it opens the task.
        assert_eq!(back.reminded(), Some(reminded));
        // Targets come back from outside: anything but https opens nothing.
        for bad in [
            "file:///etc/passwd",
            "javascript:alert(1)",
            "http://x.example/",
        ] {
            target.join = Some(bad.into());
            assert_eq!(target.meeting(), None, "{bad}");
        }
        // Join isn't a button that changes mail, nor a plain open.
        assert_eq!(quick_change(JOIN), None);
        assert!(!is_quick(JOIN));
    }

    /// A reminder's Dismiss and Snooze travel with the reminder they act
    /// on, also where a button's key takes the target's action (Android);
    /// one named by anyone else names nothing.
    #[test]
    fn a_reminders_buttons_carry_their_reminder() {
        let reminded = Reminded::Task { uid: "t".into() };
        let r = ReminderRef {
            uid: "t".into(),
            task: true,
            start: 100,
            end: 100,
            fires: 40,
            ..Default::default()
        };
        let mut target = Target::reminder(&reminded, Some(&r));
        target.action = Some(SNOOZE.into());
        let back: Target = serde_json::from_str(&serde_json::to_string(&target).unwrap()).unwrap();
        assert_eq!(back.reminder_ref(), Some(&r));
        assert!(is_reminder_action(DISMISS) && is_reminder_action(SNOOZE));
        assert_eq!(quick_change(DISMISS), None);
        assert!(!is_quick(SNOOZE));
        let bad = ReminderRef {
            uid: "t\u{0}".into(),
            ..r
        };
        assert!(Target::reminder(&reminded, Some(&bad)).reminder.is_none());
        // Its own buttons' category on iOS, with and without a meeting.
        assert_eq!(category(&reminder_buttons()), "reminder");
        let both: Vec<_> = join_button()
            .into_iter()
            .chain(reminder_buttons())
            .collect();
        assert_eq!(category(&both), "reminder-meeting-dismiss");
        assert_eq!(category(&join_button()), "reminder-meeting");
    }

    #[test]
    fn mail_is_announced_once() {
        assert!(first_announcement(&["once-a", "once-b"]));
        assert!(!first_announcement(&["once-b"]));
        // A newer message among them is still news.
        assert!(first_announcement(&["once-b", "once-c"]));
        assert!(first_announcement(&[""]));
        for i in 0..REMEMBERED {
            first_announcement(&[&format!("filler-{i}")]);
        }
        assert!(ANNOUNCED.lock().unwrap().len() <= REMEMBERED);
        // Forgotten after enough others.
        assert!(first_announcement(&["once-a"]));
    }
}
