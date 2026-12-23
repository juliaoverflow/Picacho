//! Announcements for screen readers: notices (the toast), sync progress and
//! errors, spoken without moving focus.
//!
//! On the desktop, an announcement is a live region (`aria_live`, gpui's
//! patch 0004): a hidden label, drawn only in the window that was frontmost
//! when it was made, whose value is the text. AccessKit announces a live
//! node when it is added with a name, so each announcement is a node of its
//! own (its id counts announcements): the same words twice are said twice,
//! and the one it replaces leaves without a word. Polite announcements wait
//! for the screen reader to finish; assertive ones (errors) interrupt it.
//! An announcement is drawn for `SHOWN` and then removed, so a screen reader
//! that starts later, or a window that comes to the front later, doesn't
//! hear old news.
//!
//! Phones have no accessibility tree in GPUI: there the text goes to the
//! system's own announcements (Android's `TYPE_ANNOUNCEMENT` event, iOS's
//! `UIAccessibility` announcement), only while Picacho is in front.
//!
//! Progress (downloads, listing a large mailbox) is announced sparingly
//! (`Announcer::progress`): nothing for work that ends within `QUIET`, then
//! at most every `PROGRESS_EVERY`, and its end only where its start was
//! announced.

use gpui::{
    AnyElement, AnyWindowHandle, App, Global, InteractiveElement, IntoElement, Live, ParentElement,
    Role, SharedString, StatefulInteractiveElement, Styled, Window, WindowId, div, px,
};
use std::collections::HashMap;
use std::time::Duration;
use web_time::Instant;

/// How long an announcement stays in the accessibility tree: long enough
/// for every adapter to see it (they diff each frame against the last), short
/// enough that it isn't news later.
pub(crate) const SHOWN: Duration = Duration::from_secs(10);

/// The same words at the same politeness again within this are one
/// announcement: a notice set twice by one action isn't said twice.
const REPEAT: Duration = Duration::from_secs(2);

/// Work announced as progress that finishes within this says nothing at all.
pub(crate) const QUIET: Duration = Duration::from_secs(5);

/// The least time between two progress announcements of the same work.
pub(crate) const PROGRESS_EVERY: Duration = Duration::from_secs(30);

/// The most characters an announcement keeps (a long server error is cut
/// short): screen readers read all of it, and the text is kept per window.
pub(crate) const MAX_CHARS: usize = 400;

/// The most pieces of work followed as progress at once; the oldest is
/// forgotten past it.
const MAX_PROGRESS: usize = 16;

/// How urgently an announcement is spoken.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Politeness {
    /// After what the screen reader is saying (notices, progress).
    Polite,
    /// At once, interrupting it (errors).
    Assertive,
}
impl Politeness {
    /// An error is assertive; anything else polite.
    pub(crate) fn of_error(error: bool) -> Self {
        if error { Self::Assertive } else { Self::Polite }
    }
    fn live(self) -> Live {
        match self {
            Self::Polite => Live::Polite,
            Self::Assertive => Live::Assertive,
        }
    }
    fn index(self) -> usize {
        match self {
            Self::Polite => 0,
            Self::Assertive => 1,
        }
    }
}

/// Work whose progress is announced.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Work {
    /// Downloading messages for reading offline.
    Download,
    /// Listing a large mailbox, by (account, mailbox key).
    Catalog(String, String),
    /// Sending a mail merge's messages, one after another.
    Merge,
}

/// What `Announcer::progress` and `finish` decided to say.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Say {
    Nothing,
    /// How far the work has come.
    Progress,
    /// That the work is done (its progress was announced before).
    Done,
}

#[derive(Clone, Debug)]
struct Announcement {
    /// Counts announcements: the live node's id.
    seq: u64,
    text: SharedString,
    at: Instant,
    /// The window it is spoken in: the one in front when it was made.
    window: Option<WindowId>,
}

#[derive(Clone, Copy, Debug)]
struct Followed {
    started: Instant,
    /// When its progress was last announced; `None` while quiet.
    said: Option<Instant>,
}

/// The announcements being spoken, by politeness, and the work whose
/// progress is followed. A GPUI global: every window draws the
/// announcements meant for it (`live_regions`).
#[derive(Default)]
pub(crate) struct Announcer {
    slots: [Option<Announcement>; 2],
    seq: u64,
    progress: HashMap<Work, Followed>,
}
impl Global for Announcer {}

impl Announcer {
    /// Keeps `text` to be spoken in `window`, replacing what was waiting at
    /// that politeness. The text is cleaned for speech (`clean`). Returns
    /// the announcement's number, or `None` for nothing to say (no text, or
    /// the same words just announced).
    pub(crate) fn push(
        &mut self,
        text: &str,
        politeness: Politeness,
        window: Option<WindowId>,
        now: Instant,
    ) -> Option<u64> {
        let text = clean(text)?;
        let slot = &mut self.slots[politeness.index()];
        if let Some(last) = slot
            && last.text == text
            && last.window == window
            && now.saturating_duration_since(last.at) < REPEAT
        {
            return None;
        }
        self.seq += 1;
        *slot = Some(Announcement {
            seq: self.seq,
            text: text.into(),
            at: now,
            window,
        });
        Some(self.seq)
    }

    /// Removes announcement `seq` if it still waits (it has been shown its
    /// time). Whether it did.
    pub(crate) fn expire(&mut self, seq: u64) -> bool {
        let mut removed = false;
        for slot in &mut self.slots {
            if slot.as_ref().is_some_and(|a| a.seq == seq) {
                *slot = None;
                removed = true;
            }
        }
        removed
    }

    /// Whether anything waits to be spoken.
    pub(crate) fn is_empty(&self) -> bool {
        self.slots.iter().all(Option::is_none)
    }

    /// The announcements `window` speaks, fresh at `now`: (number, text,
    /// politeness), polite first.
    pub(crate) fn for_window(
        &self,
        window: WindowId,
        now: Instant,
    ) -> impl Iterator<Item = (u64, SharedString, Politeness)> + '_ {
        [Politeness::Polite, Politeness::Assertive]
            .into_iter()
            .filter_map(move |politeness| {
                let a = self.slots[politeness.index()].as_ref()?;
                (a.window == Some(window) && now.saturating_duration_since(a.at) < SHOWN)
                    .then(|| (a.seq, a.text.clone(), politeness))
            })
    }

    /// `work` has come `done` of `total` at `now`: whether to announce how
    /// far. Silent for its first `QUIET`, then at most every
    /// `PROGRESS_EVERY`. Finished work (`done >= total`) is `finish`ed.
    pub(crate) fn progress(&mut self, work: Work, done: usize, total: usize, now: Instant) -> Say {
        if total == 0 || done >= total {
            return self.finish(&work);
        }
        if !self.progress.contains_key(&work) && self.progress.len() >= MAX_PROGRESS {
            // Forget the work followed longest: what is announced stays bounded.
            if let Some(oldest) = self
                .progress
                .iter()
                .min_by_key(|(_, f)| f.started)
                .map(|(w, _)| w.clone())
            {
                self.progress.remove(&oldest);
            }
        }
        let followed = self.progress.entry(work).or_insert(Followed {
            started: now,
            said: None,
        });
        let due = match followed.said {
            None => now.saturating_duration_since(followed.started) >= QUIET,
            Some(said) => now.saturating_duration_since(said) >= PROGRESS_EVERY,
        };
        if due {
            followed.said = Some(now);
            Say::Progress
        } else {
            Say::Nothing
        }
    }

    /// `work` is done, or stopped: `Done` where its progress was announced
    /// (the person heard it start), else nothing. Forgets it either way.
    pub(crate) fn finish(&mut self, work: &Work) -> Say {
        match self.progress.remove(work) {
            Some(Followed { said: Some(_), .. }) => Say::Done,
            _ => Say::Nothing,
        }
    }

    /// Forgets `work` without a word (it was cancelled, or its mailbox
    /// closed).
    pub(crate) fn forget(&mut self, work: &Work) {
        self.progress.remove(work);
    }

    /// How many pieces of work are followed (for tests of its bound).
    #[cfg(test)]
    pub(crate) fn followed(&self) -> usize {
        self.progress.len()
    }
}

/// `text` as it is spoken: control characters (line breaks, tabs) as
/// spaces, runs of white space as one, trimmed, and cut to `MAX_CHARS` at
/// a word where one is near. `None` when nothing is left.
pub(crate) fn clean(text: &str) -> Option<String> {
    let mut out = String::with_capacity(text.len().min(MAX_CHARS * 4));
    let mut chars = 0;
    let mut space = false;
    let mut cut = false;
    for c in text.chars() {
        if c.is_whitespace() || c.is_control() {
            space = !out.is_empty();
            continue;
        }
        let extra = usize::from(space);
        if chars + extra + 1 > MAX_CHARS {
            cut = true;
            break;
        }
        if space {
            out.push(' ');
            chars += 1;
            space = false;
        }
        out.push(c);
        chars += 1;
    }
    if out.is_empty() {
        return None;
    }
    if cut {
        // Back to the last word's end, unless that loses most of the text.
        if let Some(at) = out.rfind(' ')
            && out[..at].chars().count() >= MAX_CHARS * 3 / 4
        {
            out.truncate(at);
        } else if chars >= MAX_CHARS {
            // Room for the ellipsis.
            let last = out.char_indices().last().map_or(0, |(i, _)| i);
            out.truncate(last);
        }
        out.push('…');
    }
    Some(out)
}

/// Announces `text` to screen readers: in the frontmost window on the
/// desktop, through the system on phones. Nothing when there is nothing to
/// say or no window in front.
pub(crate) fn announce(cx: &mut App, text: impl AsRef<str>, politeness: Politeness) {
    // Locked, the lock screen hides what Picacho is doing: speech too
    // (its own errors are a live region on it).
    if super::applock::covered(cx) {
        return;
    }
    let text = text.as_ref();
    let window = cx.active_window();
    // On the desktop, only a window in front speaks: with none (Picacho in
    // the background), nothing is kept to be said later.
    #[cfg(any(test, not(any(target_os = "android", target_os = "ios"))))]
    if window.is_none() {
        return;
    }
    let now = Instant::now();
    let Some(seq) =
        cx.default_global::<Announcer>()
            .push(text, politeness, window.map(|w| w.window_id()), now)
    else {
        return;
    };
    #[cfg(all(any(target_os = "android", target_os = "ios"), not(test)))]
    if let Some(spoken) = clean(text) {
        system::announce(cx, spoken, politeness);
    }
    let Some(window) = window else {
        return;
    };
    redraw(window, cx);
    // Out of the tree once shown its time.
    cx.spawn(async move |cx| {
        cx.background_executor().timer(SHOWN).await;
        cx.update(|cx| {
            if cx.default_global::<Announcer>().expire(seq) {
                redraw(window, cx);
            }
        });
    })
    .detach();
}

/// Draws `window` again, where the announcement is (or was) drawn: once
/// the current update is done, since an announcement is usually made while
/// that window is being updated (and can't be updated again inside it).
fn redraw(window: AnyWindowHandle, cx: &mut App) {
    cx.defer(move |cx| {
        // A window closed meanwhile has nothing to draw.
        let _ = window.update(cx, |_, window, _| window.refresh());
    });
}

/// Follows `work`'s progress (`Announcer::progress`), saying `progress()`
/// when due.
pub(crate) fn progress(
    cx: &mut App,
    work: Work,
    done: usize,
    total: usize,
    progress: impl FnOnce() -> String,
    finished: impl FnOnce() -> String,
) {
    let say = cx
        .default_global::<Announcer>()
        .progress(work, done, total, Instant::now());
    match say {
        Say::Progress => announce(cx, progress(), Politeness::Polite),
        Say::Done => announce(cx, finished(), Politeness::Polite),
        Say::Nothing => {}
    }
}

/// `work` stopped: says `stopped()` where its progress was announced.
pub(crate) fn finish(cx: &mut App, work: &Work, stopped: impl FnOnce() -> String) {
    if cx.default_global::<Announcer>().finish(work) == Say::Done {
        announce(cx, stopped(), Politeness::Polite);
    }
}

/// Stops following `work` without a word.
pub(crate) fn forget(cx: &mut App, work: &Work) {
    if let Some(announcer) = cx.try_global::<Announcer>()
        && announcer.progress.contains_key(work)
    {
        cx.global_mut::<Announcer>().forget(work);
    }
}

/// The live regions `window` draws: a hidden label for each announcement
/// meant for it, absolutely placed (out of the layout) and without size.
/// Nothing while there is none, so a window without announcements draws
/// nothing extra.
pub(crate) fn live_regions(window: &Window, cx: &App) -> Option<AnyElement> {
    let announcer = cx.try_global::<Announcer>()?;
    if announcer.is_empty() || super::applock::covered(cx) {
        return None;
    }
    let id = window.window_handle().window_id();
    let mut regions = announcer.for_window(id, Instant::now()).peekable();
    regions.peek()?;
    Some(
        div()
            .absolute()
            .top_0()
            .left_0()
            .size_0()
            .overflow_hidden()
            .children(regions.map(|(seq, text, politeness)| {
                let name = match politeness {
                    Politeness::Polite => "announce-polite",
                    Politeness::Assertive => "announce-assertive",
                };
                div()
                    .id((name, seq))
                    .debug_selector(move || name.into())
                    .role(Role::Label)
                    .aria_value(text)
                    .aria_live(politeness.live())
                    .aria_atomic(true)
                    .absolute()
                    .size(px(1.))
            }))
            .into_any_element(),
    )
}

/// The phones' own announcements.
#[cfg(all(any(target_os = "android", target_os = "ios"), not(test)))]
mod system {
    use super::Politeness;
    use gpui::App;

    /// Hands `text` to the system's screen reader (TalkBack, VoiceOver),
    /// off the UI thread on Android (a call into Java).
    pub(super) fn announce(cx: &mut App, text: String, politeness: Politeness) {
        #[cfg(target_os = "android")]
        {
            let _ = politeness;
            cx.background_executor()
                .spawn(async move { crate::android::announce(&text) })
                .detach();
        }
        #[cfg(target_os = "ios")]
        {
            let _ = cx;
            crate::ios::announce(&text, politeness == Politeness::Assertive);
        }
    }
}

/// What the main window announces of its own work: downloads, a large
/// mailbox's listing and Refresh.
impl super::MailApp {
    /// Downloads' progress, after their counts were read again: how far
    /// (sparingly), then done, paused or waiting where that was announced.
    pub(super) fn announce_download(&mut self, cx: &mut gpui::Context<Self>) {
        let d = &self.download;
        let (total, missing, active, paused) = (d.total, d.missing, d.active, d.paused);
        if total == 0 {
            forget(cx, &Work::Download);
            return;
        }
        let done = total.saturating_sub(missing);
        if missing == 0 {
            progress(cx, Work::Download, total, total, String::new, || {
                t!(
                    "ui-all-messages-downloaded",
                    shown = super::fmt_count(total),
                    count = total
                )
            });
        } else if active {
            progress(
                cx,
                Work::Download,
                done,
                total,
                || {
                    t!(
                        "announce-downloading",
                        done = super::fmt_count(done),
                        total = super::fmt_count(total)
                    )
                },
                String::new,
            );
        } else {
            finish(cx, &Work::Download, || {
                if paused {
                    t!("ui-download-paused").to_owned()
                } else {
                    t!("ui-waiting-to-download").to_owned()
                }
            });
        }
    }

    /// A mailbox's listing came `progress` far; `shown` while it is the
    /// open one (only its listing is announced).
    pub(super) fn announce_catalog(
        &mut self,
        (account, mailbox): &(String, String),
        progress: super::catalog::Progress,
        shown: bool,
        cx: &mut gpui::Context<Self>,
    ) {
        let work = Work::Catalog(account.clone(), mailbox.clone());
        if !shown {
            forget(cx, &work);
            return;
        }
        let (listed, total) = (progress.cataloged, progress.total);
        self::progress(
            cx,
            work,
            listed,
            total,
            || {
                t!(
                    "announce-listing-mail",
                    listed = super::fmt_count(listed),
                    total = super::fmt_count(total)
                )
            },
            || {
                t!(
                    "announce-listed-mail",
                    shown = super::fmt_count(total),
                    count = total
                )
            },
        );
    }

    /// Refresh started: says so, and follows it to its end
    /// (`announce_refresh_finished`).
    pub(super) fn announce_refresh_started(&mut self, cx: &mut gpui::Context<Self>) {
        if self.manual_refresh.is_empty() {
            return;
        }
        self.refresh_failures.get_or_insert_with(Vec::new);
        announce(
            cx,
            t!("ui-checking-the-server-for-mail"),
            Politeness::Polite,
        );
    }

    /// Refresh couldn't check account `id`.
    pub(super) fn note_refresh_failure(&mut self, id: &str) {
        let Some(failures) = &mut self.refresh_failures else {
            return;
        };
        let Some(account) = self.accounts.iter().find(|a| a.id == id) else {
            return;
        };
        let label = account.label();
        if !failures.iter().any(|f| f == label) {
            failures.push(label.to_owned());
        }
    }

    /// Once nothing Refresh asked for is still running: that it finished,
    /// or (at once) which accounts it couldn't reach.
    pub(super) fn announce_refresh_finished(&mut self, cx: &mut gpui::Context<Self>) {
        if !self.manual_refresh.is_empty() {
            return;
        }
        let Some(failures) = self.refresh_failures.take() else {
            return;
        };
        if failures.is_empty() {
            announce(cx, t!("announce-checked-for-mail"), Politeness::Polite);
        } else {
            let accounts = list_names(&failures);
            announce(
                cx,
                t!("ui-couldnt-be-reached-refresh-to-try", accounts = accounts),
                Politeness::Assertive,
            );
        }
    }
}

/// Names as a list read out: "A", "A and B", "A and 2 more".
fn list_names(names: &[String]) -> String {
    match names {
        [] => String::new(),
        [one] => one.clone(),
        [first, second] => t!("ui-and", label = first, label2 = second),
        [first, rest @ ..] => t!("ui-and-more", label = first, count = rest.len()),
    }
}
