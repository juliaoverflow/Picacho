//! Meeting polls: a few times proposed to people outside the calendar's
//! server, who answer by mail, and the winning time sent to everyone as an
//! invitation once the answers settle.
//!
//! A poll goes out as an ordinary message from one of your accounts, its
//! subject ending in the poll's token, `(#id)`. People answer by replying:
//! the message's Answer link (`mailto:`) opens a reply with every time
//! listed and `yes` beside each, for them to change to `maybe` or `no`, and
//! each time's own link answers yes to it alone. Any mail client can do
//! this; nothing is hosted anywhere.
//!
//! Replies are found by the token in their subject, or by naming the poll's
//! message in References (`check_meeting_polls`), from the poll's people
//! only, never automatic mail. A ballot (`read_ballot`) is read from the
//! reply's own text: numbered lines (`2. Tue 15 Dec: no`), or a word and
//! numbers (`yes: 1, 3`), in any language Picacho speaks; quoted lines are
//! skipped, and the first answer to a time counts, so a quoted earlier
//! ballot doesn't. A newer reply from someone replaces their ballot.
//!
//! A poll settles when everyone has answered, or when it closes with at
//! least one answer. The time chosen (`Poll::best`) is one still ahead and
//! still free in your calendars, with the fewest no's, then the most yes's,
//! then the most maybe's, then the earliest; a time nobody can make isn't
//! chosen. With auto-send on, the event is made in the calendar new events
//! go to and its invitations sent (`schedule_poll`); without a calendar the
//! invitation goes by mail alone. With it off, the poll waits for you to
//! pick.
//!
//! The window and the background monitor may both check: every change is
//! one transaction under the database's write lock (`update_polls`), and a
//! poll being scheduled is claimed there first (`State::Scheduling`), so
//! only one process sends it; a claim older than `CLAIM_FOR` is left for
//! the person to pick.
use super::*;
use crate::sync::ical::{self, Event};
use serde::{Deserialize, Serialize};

/// Preference holding the polls (JSON).
pub const PREFERENCE: &str = "meeting_polls";
/// Most polls kept: the oldest finished ones go first.
pub const MOST_POLLS: usize = 100;
/// Most times a poll proposes, and most people it asks.
pub const MOST_SLOTS: usize = 10;
pub const MOST_ATTENDEES: usize = 50;
/// Longest a poll stays open, in days.
pub const MOST_DAYS_OPEN: i64 = 30;
/// Longest a title, place or note kept, in characters.
const MOST_TITLE: usize = 160;
const MOST_NOTES: usize = 2000;
/// Most characters of a reply read for answers.
const MOST_READ: usize = 20_000;
/// Most replies read for each poll at a check.
const MOST_REPLIES: usize = 500;
/// A poll another process began scheduling is left to it this long.
const CLAIM_FOR: i64 = 10 * 60;
/// Clocks differ: replies dated a little before the poll still count.
const SKEW: i64 = 10 * 60;
/// Letters of a poll's id: no look-alikes (0/o, 1/l).
const ID_LETTERS: &[u8] = b"abcdefghijkmnpqrstuvwxyz23456789";
const ID_LENGTH: usize = 6;

/// One person's answer to one time.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Answer {
    Yes,
    Maybe,
    No,
}

/// A reply's ballot: who, when, and their answers.
type Reply = (String, i64, Vec<Option<Answer>>);

/// One person's answers, a time each (`None`: not answered).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ballot {
    /// Lowercase address.
    pub voter: String,
    /// When the reply it came in was sent.
    pub at: i64,
    pub answers: Vec<Option<Answer>>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum State {
    #[default]
    Open,
    /// Settled, waiting for you to choose; `slot` is the best time.
    Ready {
        slot: usize,
    },
    /// Being scheduled by some process since `since`.
    Scheduling {
        slot: usize,
        since: i64,
    },
    /// Sent as an invitation: the event's UID.
    Scheduled {
        slot: usize,
        uid: String,
    },
    /// Settled without a time anyone can make.
    NoTime,
    Cancelled,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Poll {
    pub id: String,
    /// The account it was sent from (its id).
    pub account: String,
    pub title: String,
    #[serde(default)]
    pub location: String,
    #[serde(default)]
    pub notes: String,
    /// The meeting's length, in seconds.
    pub length: i64,
    /// The zone its times are written in (IANA); empty for this computer's.
    #[serde(default)]
    pub zone: String,
    /// The times proposed: their starts, in order.
    pub slots: Vec<i64>,
    /// Who is asked: lowercase addresses.
    pub attendees: Vec<String>,
    #[serde(default)]
    pub ballots: Vec<Ballot>,
    pub created: i64,
    /// When it settles with whatever answers there are.
    pub closes: i64,
    /// Send the invitation by itself once it settles.
    #[serde(default)]
    pub auto_send: bool,
    #[serde(default)]
    pub state: State,
    /// Why scheduling it last failed, if it did.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub error: String,
}

/// How one time stands.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Tally {
    pub yes: usize,
    pub maybe: usize,
    pub no: usize,
}

/// A poll to start.
#[derive(Clone, Debug, Default)]
pub struct NewPoll {
    pub account: String,
    pub title: String,
    pub location: String,
    pub notes: String,
    pub length: i64,
    pub slots: Vec<i64>,
    pub attendees: Vec<String>,
    /// How many days it stays open.
    pub days_open: i64,
    pub auto_send: bool,
}

/// What a check found, for telling the person.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PollCheck {
    /// New or changed ballots, over every poll.
    pub answers: usize,
    /// Polls sent as invitations: their titles.
    pub scheduled: Vec<String>,
    /// Polls waiting for you to pick a time, or that found none.
    pub ready: Vec<String>,
    pub no_time: Vec<String>,
    /// Polls whose invitation couldn't be sent: (title, why).
    pub failed: Vec<(String, String)>,
}

impl PollCheck {
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }
}

/// One line, at most `most` characters.
fn one_line(text: &str, most: usize) -> String {
    text.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .take(most)
        .collect()
}

/// A new random poll id.
pub fn new_id() -> String {
    use rand::RngExt as _;
    let mut rng = rand::rng();
    (0..ID_LENGTH)
        .map(|_| ID_LETTERS[rng.random_range(0..ID_LETTERS.len())] as char)
        .collect()
}

/// The poll id a subject's token names, if any: `(#id)`, in any case.
pub fn id_in_subject(subject: &str) -> Option<String> {
    let lower = subject.to_lowercase();
    let mut rest = lower.as_str();
    while let Some(at) = rest.find("(#") {
        let after = &rest[at + 2..];
        let id: String = after
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric())
            .collect();
        if id.len() == ID_LENGTH && after[id.len()..].starts_with(')') {
            return Some(id);
        }
        rest = after;
    }
    None
}

/// The words answers are written with, lowercase, in every language
/// Picacho speaks, and the marks people use.
fn answer_words() -> &'static [(String, Answer)] {
    static WORDS: std::sync::OnceLock<Vec<(String, Answer)>> = std::sync::OnceLock::new();
    WORDS.get_or_init(|| {
        let mut out: Vec<(String, Answer)> = [
            ("y", Answer::Yes),
            ("ok", Answer::Yes),
            ("✓", Answer::Yes),
            ("✔", Answer::Yes),
            ("✅", Answer::Yes),
            ("n", Answer::No),
            ("x", Answer::No),
            ("✗", Answer::No),
            ("✘", Answer::No),
            ("❌", Answer::No),
            ("?", Answer::Maybe),
        ]
        .into_iter()
        .map(|(w, a)| (w.to_owned(), a))
        .collect();
        for words in crate::i18n::in_every_language(|| {
            [
                (t!("meetings-answer-yes"), Answer::Yes),
                (t!("meetings-answer-maybe"), Answer::Maybe),
                (t!("meetings-answer-no"), Answer::No),
            ]
            .map(|(w, a)| (w.to_lowercase(), a))
        }) {
            for (w, a) in words {
                if !w.is_empty() && !out.iter().any(|(o, _)| *o == w) {
                    out.push((w, a));
                }
            }
        }
        out
    })
}

fn answer_of(word: &str) -> Option<Answer> {
    let word = word
        .trim_matches(|c: char| c.is_whitespace() || ".,;:!()[]*_\"'“”«»".contains(c))
        .to_lowercase();
    if word.is_empty() {
        return None;
    }
    answer_words()
        .iter()
        .find(|(w, _)| *w == word)
        .map(|(_, a)| *a)
}

/// A time's number at the start of `line` (`2.`, `2)`, `[2]`, `#2`, `2:`),
/// and what follows it.
fn numbered(line: &str) -> Option<(usize, &str)> {
    let line = line.trim_start_matches(|c: char| c.is_whitespace() || "-*•[#(".contains(c));
    let digits = line.chars().take_while(char::is_ascii_digit).count();
    if digits == 0 || digits > 2 {
        return None;
    }
    let n: usize = line[..digits].parse().ok()?;
    let rest = &line[digits..];
    let rest = rest.strip_prefix(['.', ')', ']', ':', '-']).unwrap_or(rest);
    // `12:30` is a time, not the 12th.
    if rest.starts_with(|c: char| c.is_ascii_digit()) {
        return None;
    }
    Some((n, rest))
}

/// The answers in a reply's text to a poll of `slots` times, if it gives
/// any: numbered lines ending in an answer (`2. Tue 15 Dec: no`, `2 yes`),
/// or an answer and numbers (`yes: 1, 3`). Quoted lines are skipped, and a
/// time's first answer is the one that counts.
pub fn read_ballot(text: &str, slots: usize) -> Option<Vec<Option<Answer>>> {
    let mut answers = vec![None; slots];
    let mut cut: String = text.chars().take(MOST_READ).collect();
    cut = cut.replace('\r', "");
    for line in cut.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('>') || line.starts_with('|') {
            continue;
        }
        if let Some((n, rest)) = numbered(line) {
            let last = rest
                .rsplit(|c: char| c.is_whitespace() || c == ':' || c == '=' || c == '–')
                .find(|w| !w.trim().is_empty())
                .unwrap_or_default();
            if let Some(a) = answer_of(last)
                && (1..=slots).contains(&n)
                && answers[n - 1].is_none()
            {
                answers[n - 1] = Some(a);
            }
            continue;
        }
        // `yes: 1, 3`
        let (head, tail) = match line.split_once(':') {
            Some((h, t)) => (h, t),
            None => line.split_once(char::is_whitespace).unwrap_or((line, "")),
        };
        let Some(a) = answer_of(head) else {
            continue;
        };
        let numbers: Vec<usize> = tail
            .split(|c: char| c == ',' || c == ';' || c.is_whitespace())
            .filter(|w| !w.is_empty())
            .map(|w| {
                w.trim_matches(|c: char| !c.is_ascii_digit())
                    .parse::<usize>()
            })
            .collect::<std::result::Result<_, _>>()
            .unwrap_or_default();
        for n in numbers {
            if (1..=slots).contains(&n) && answers[n - 1].is_none() {
                answers[n - 1] = Some(a);
            }
        }
    }
    answers.iter().any(Option::is_some).then_some(answers)
}

/// Times to propose from free `windows` (in order), `length` long: each
/// window's first, a second where it has room for one an hour later, at
/// most two a day, at most `most`.
pub fn suggest_slots(windows: &[(i64, i64)], length: i64, most: usize) -> Vec<i64> {
    use super::scheduling::{date_of, here};
    let length = length.max(super::scheduling::STEP);
    let mut out: Vec<i64> = Vec::new();
    let mut per_day: Vec<(chrono::NaiveDate, usize)> = Vec::new();
    for &(s, e) in windows {
        let mut start = s;
        while start + length <= e && out.len() < most {
            let day = date_of(start, here());
            let count = match per_day.iter_mut().find(|(d, _)| *d == day) {
                Some((_, n)) => n,
                None => {
                    per_day.push((day, 0));
                    &mut per_day.last_mut().expect("just pushed").1
                }
            };
            if *count >= 2 {
                break;
            }
            *count += 1;
            out.push(start);
            start += length.max(3600);
        }
        if out.len() >= most {
            break;
        }
    }
    out
}

/// `text` for a `mailto:` field: percent-encoded as RFC 6068 asks.
fn mailto_encoded(text: &str) -> String {
    use percent_encoding::{AsciiSet, NON_ALPHANUMERIC, utf8_percent_encode};
    const KEEP: &AsciiSet = &NON_ALPHANUMERIC
        .remove(b'-')
        .remove(b'.')
        .remove(b'_')
        .remove(b'~');
    utf8_percent_encode(text, KEEP).to_string()
}

impl Poll {
    pub fn zone(&self) -> super::scheduling::Zone {
        super::scheduling::find_zone(&self.zone).or_else(super::scheduling::here)
    }

    /// Its subject: the title and the token replies are found by.
    pub fn subject(&self) -> String {
        format!(
            "{} (#{})",
            t!("meetings-poll-subject", title = self.title.as_str()),
            self.id
        )
    }

    /// Time `i` as written for people: its day and hours.
    pub fn slot_text(&self, i: usize) -> String {
        use super::scheduling::{clock, written};
        let zone = self.zone();
        let Some(&s) = self.slots.get(i) else {
            return String::new();
        };
        format!(
            "{}, {} – {}",
            written(s, zone, t!("dates-weekday-month-day")),
            clock(s, zone),
            clock(s + self.length, zone)
        )
    }

    /// Each time's standing.
    pub fn tallies(&self) -> Vec<Tally> {
        let mut out = vec![Tally::default(); self.slots.len()];
        for b in &self.ballots {
            for (t, a) in out.iter_mut().zip(&b.answers) {
                match a {
                    Some(Answer::Yes) => t.yes += 1,
                    Some(Answer::Maybe) => t.maybe += 1,
                    Some(Answer::No) => t.no += 1,
                    None => {}
                }
            }
        }
        out
    }

    pub fn everyone_answered(&self) -> bool {
        self.attendees
            .iter()
            .all(|a| self.ballots.iter().any(|b| b.voter == *a))
    }

    pub fn is_open(&self) -> bool {
        matches!(self.state, State::Open | State::Ready { .. })
    }

    /// The time to meet: ahead of `now`, free of `busy` (yours), someone
    /// able to come, then the fewest no's, most yes's, most maybe's, the
    /// earliest.
    pub fn best(&self, now: i64, busy: &[(i64, i64)]) -> Option<usize> {
        self.tallies()
            .into_iter()
            .enumerate()
            .filter(|&(i, t)| {
                let s = self.slots[i];
                s > now
                    && t.yes + t.maybe > 0
                    && !busy.iter().any(|&(b, e)| b < s + self.length && e > s)
            })
            .min_by_key(|&(i, t)| {
                (
                    t.no,
                    std::cmp::Reverse(t.yes),
                    std::cmp::Reverse(t.maybe),
                    self.slots[i],
                )
            })
            .map(|(i, _)| i)
    }

    /// Records `voter`'s answers sent at `at`, replacing an older ballot of
    /// theirs. Whether anything changed.
    pub fn record(&mut self, voter: &str, at: i64, answers: Vec<Option<Answer>>) -> bool {
        let voter = voter.trim().to_lowercase();
        if !self.attendees.contains(&voter) || answers.len() != self.slots.len() {
            return false;
        }
        match self.ballots.iter_mut().find(|b| b.voter == voter) {
            Some(b) if b.at > at || (b.at == at && b.answers == answers) => false,
            Some(b) => {
                b.at = at;
                b.answers = answers;
                true
            }
            None => {
                self.ballots.push(Ballot { voter, at, answers });
                true
            }
        }
    }

    /// Whether its answers are in: everyone's, or it closed with some.
    pub fn settled(&self, now: i64) -> bool {
        !self.ballots.is_empty() && (self.everyone_answered() || now >= self.closes)
    }

    /// The reply its Answer link opens: every time, `chosen`'s yes and the
    /// others no where one is chosen, else all yes.
    pub fn ballot_form(&self, chosen: Option<usize>) -> String {
        let mut lines = vec![t!("meetings-poll-form-intro").to_owned(), String::new()];
        for i in 0..self.slots.len() {
            let answer = match chosen {
                Some(c) if c != i => t!("meetings-answer-no"),
                _ => t!("meetings-answer-yes"),
            };
            lines.push(format!("{}. {}: {answer}", i + 1, self.slot_text(i)));
        }
        lines.join("\r\n")
    }

    /// A `mailto:` link answering the poll, to `organizer`.
    pub fn answer_link(&self, organizer: &str, chosen: Option<usize>) -> String {
        format!(
            "mailto:{}?subject={}&body={}",
            mailto_encoded(organizer),
            mailto_encoded(&format!("Re: {}", self.subject())),
            mailto_encoded(&self.ballot_form(chosen))
        )
    }

    /// The poll's message, plain and as HTML (a fragment), from `name`.
    pub fn message(&self, organizer: &str, name: &str) -> (String, String) {
        use crate::manage::printing::escape_html as esc;
        let zone = self.zone();
        let first = self.slots.first().copied().unwrap_or(self.created);
        let zone_name = format!(
            "{}, {}",
            super::scheduling::zone_city(zone),
            super::scheduling::abbreviation(first, zone)
        );
        let who = if name.trim().is_empty() {
            organizer
        } else {
            name
        };
        let intro = t!(
            "meetings-poll-intro",
            name = who,
            title = self.title.as_str()
        );
        let times = t!("meetings-poll-times", zone = zone_name.as_str());
        let how = t!("meetings-poll-how");
        let mut plain = vec![intro.clone(), String::new()];
        if !self.location.is_empty() {
            plain.push(t!("meetings-poll-where", place = self.location.as_str()));
        }
        plain.push(times.clone());
        for i in 0..self.slots.len() {
            plain.push(format!("{}. {}", i + 1, self.slot_text(i)));
        }
        plain.push(String::new());
        // No example answers: a reply quoting this without `>` would
        // read as them.
        plain.push(how.to_owned());
        if !self.notes.is_empty() {
            plain.push(String::new());
            plain.push(self.notes.clone());
        }
        let mut html = format!("<p>{}</p>", esc(&intro, false));
        if !self.location.is_empty() {
            html.push_str(&format!(
                "<p>{}</p>",
                esc(
                    &t!("meetings-poll-where", place = self.location.as_str()),
                    false
                )
            ));
        }
        html.push_str(&format!("<p>{}</p><ol>", esc(&times, false)));
        for i in 0..self.slots.len() {
            html.push_str(&format!(
                "<li>{} — <a href=\"{}\">{}</a></li>",
                esc(&self.slot_text(i), false),
                esc(&self.answer_link(organizer, Some(i)), true),
                esc(t!("meetings-poll-only-this"), false)
            ));
        }
        html.push_str(&format!(
            "</ol><p><a href=\"{}\">{}</a></p><p>{}</p>",
            esc(&self.answer_link(organizer, None), true),
            esc(t!("meetings-poll-answer"), false),
            esc(how, false)
        ));
        if !self.notes.is_empty() {
            html.push_str(&format!("<p>{}</p>", esc(&self.notes, false)));
        }
        (plain.join("\r\n"), html)
    }

    /// The event the poll became, at time `slot`.
    fn event(&self, slot: usize, organizer: &Account) -> Event {
        let start = self.slots[slot];
        Event {
            summary: self.title.clone(),
            location: self.location.clone(),
            description: self.notes.clone(),
            start,
            end: start + self.length,
            tzid: self
                .zone()
                .map(|z| z.name().to_owned())
                .or_else(calendar::local_zone)
                .unwrap_or_default(),
            organizer: Some(ical::Attendee {
                email: organizer.email.clone(),
                name: organizer.name.clone(),
                ..Default::default()
            }),
            attendees: self
                .attendees
                .iter()
                .map(|a| ical::Attendee {
                    email: a.clone(),
                    ..Default::default()
                })
                .collect(),
            ..Default::default()
        }
    }
}

/// The oldest finished polls go first, past `MOST_POLLS`.
fn trimmed(polls: &mut Vec<Poll>) {
    while polls.len() > MOST_POLLS {
        let at = polls
            .iter()
            .enumerate()
            .filter(|(_, p)| !p.is_open())
            .min_by_key(|(_, p)| p.created)
            .or_else(|| polls.iter().enumerate().min_by_key(|(_, p)| p.created))
            .map(|(i, _)| i)
            .expect("not empty");
        polls.remove(at);
    }
}

impl Backend {
    pub fn meeting_polls(&self) -> Vec<Poll> {
        self.store
            .preference(PREFERENCE)
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }

    /// Changes the polls in one transaction under the database's write
    /// lock: the window and the background monitor are separate
    /// processes, and a poll claimed by one mustn't be claimed by the
    /// other from a copy read before.
    fn update_polls<T>(&self, f: impl FnOnce(&mut Vec<Poll>) -> T) -> Result<T> {
        self.store.update_preference(PREFERENCE, |current| {
            let mut polls: Vec<Poll> = current
                .as_deref()
                .and_then(|s| serde_json::from_str(s).ok())
                .unwrap_or_default();
            let before = polls.clone();
            let out = f(&mut polls);
            trimmed(&mut polls);
            let next = if polls == before {
                current
            } else {
                serde_json::to_string(&polls).ok().or(current)
            };
            (next, out)
        })
    }

    #[cfg(test)]
    fn save_meeting_polls(&self, polls: &[Poll]) -> Result<()> {
        let kept = polls.to_vec();
        self.update_polls(|all| *all = kept)
    }

    fn change_poll<T>(&self, id: &str, f: impl FnOnce(&mut Poll) -> Result<T>) -> Result<T> {
        self.update_polls(|polls| {
            let poll = polls
                .iter_mut()
                .find(|p| p.id == id)
                .with_context(|| t!("meetings-poll-gone"))?;
            f(poll)
        })?
    }

    /// Sends a new poll from its account, and keeps it.
    pub fn start_meeting_poll(&self, new: NewPoll) -> Result<Poll> {
        let now = chrono::Utc::now().timestamp();
        let a = self
            .store
            .accounts()?
            .into_iter()
            .find(|a| a.id == new.account)
            .with_context(|| t!("meetings-poll-no-account"))?;
        let title = one_line(&new.title, MOST_TITLE);
        ensure!(!title.is_empty(), t!("meetings-poll-needs-title"));
        let mut attendees: Vec<String> = Vec::new();
        for a in &new.attendees {
            let a = a.trim().trim_matches(['<', '>']).to_lowercase();
            ensure!(
                a.contains('@') && !a.contains(|c: char| c.is_whitespace() || c.is_control()),
                t!("meetings-poll-bad-address", address = a.as_str())
            );
            if !attendees.contains(&a) {
                attendees.push(a);
            }
        }
        let own: Vec<String> = own_addresses(&a);
        attendees.retain(|g| !own.contains(g));
        ensure!(!attendees.is_empty(), t!("meetings-poll-needs-people"));
        ensure!(
            attendees.len() <= MOST_ATTENDEES,
            t!("meetings-poll-too-many-people", most = MOST_ATTENDEES)
        );
        let mut slots: Vec<i64> = new.slots.iter().copied().filter(|s| *s > now).collect();
        slots.sort_unstable();
        slots.dedup();
        ensure!(slots.len() >= 2, t!("meetings-poll-needs-times"));
        ensure!(
            slots.len() <= MOST_SLOTS,
            t!("meetings-poll-too-many-times", most = MOST_SLOTS)
        );
        let length = new.length.clamp(5 * 60, super::scheduling::MOST_LENGTH);
        let days = new.days_open.clamp(1, MOST_DAYS_OPEN);
        // Closed by the first time at the latest: after it, the poll can't
        // be met as proposed.
        let closes = (now + days * 86_400).min(slots[0]);
        let poll = Poll {
            id: new_id(),
            account: a.id.clone(),
            title,
            location: one_line(&new.location, MOST_TITLE),
            notes: new.notes.trim().chars().take(MOST_NOTES).collect(),
            length,
            zone: calendar::local_zone().unwrap_or_default(),
            slots,
            attendees,
            ballots: Vec::new(),
            created: now,
            closes,
            auto_send: new.auto_send,
            state: State::Open,
            error: String::new(),
        };
        let (subject, (body, html)) =
            crate::i18n::in_outgoing(|| (poll.subject(), poll.message(&a.email, &a.name)));
        let draft = Draft {
            id: uuid::Uuid::new_v4().to_string(),
            account: a.id.clone(),
            to: poll.attendees.join(", "),
            subject,
            body,
            formatted: true,
            html,
            ..Draft::default()
        };
        self.send(&a, &draft)?;
        let kept = poll.clone();
        self.update_polls(|polls| polls.push(kept))?;
        Ok(poll)
    }

    /// Stops a poll; nobody is told, and its answers are kept.
    pub fn cancel_meeting_poll(&self, id: &str) -> Result<()> {
        self.change_poll(id, |p| {
            ensure!(
                !matches!(p.state, State::Scheduled { .. }),
                t!("meetings-poll-already-sent")
            );
            p.state = State::Cancelled;
            Ok(())
        })
    }

    /// Forgets a poll altogether.
    pub fn forget_meeting_poll(&self, id: &str) -> Result<()> {
        self.update_polls(|polls| polls.retain(|p| p.id != id))
    }

    /// Sends poll `id`'s invitation for time `slot`, as you chose.
    pub fn schedule_meeting_poll(&self, id: &str, slot: usize) -> Result<String> {
        let now = chrono::Utc::now().timestamp();
        let poll = self.change_poll(id, |p| {
            ensure!(slot < p.slots.len(), t!("meetings-poll-gone"));
            if let State::Scheduling { since, .. } = p.state {
                ensure!(now - since > CLAIM_FOR, t!("meetings-poll-being-sent"));
            }
            ensure!(
                !matches!(p.state, State::Scheduled { .. }),
                t!("meetings-poll-already-sent")
            );
            p.state = State::Scheduling { slot, since: now };
            Ok(p.clone())
        })?;
        self.finish_scheduling(&poll, slot)
    }

    /// Makes `poll`'s event at `slot` and sends its invitation, then notes
    /// how that went. The event's UID.
    fn finish_scheduling(&self, poll: &Poll, slot: usize) -> Result<String> {
        let sent = self.schedule_poll(poll, slot);
        self.change_poll(&poll.id, |p| {
            match &sent {
                Ok(uid) => {
                    p.state = State::Scheduled {
                        slot,
                        uid: uid.clone(),
                    };
                    p.error.clear();
                }
                Err(e) => {
                    p.state = State::Ready { slot };
                    p.error = format!("{e:#}");
                }
            }
            Ok(())
        })?;
        sent
    }

    fn schedule_poll(&self, poll: &Poll, slot: usize) -> Result<String> {
        let a = self
            .store
            .accounts()?
            .into_iter()
            .find(|a| a.id == poll.account)
            .with_context(|| t!("meetings-poll-no-account"))?;
        let mut event = poll.event(slot, &a);
        if self.default_calendar().is_some() {
            let saved = self.save_event(event, None)?;
            self.send_invitations(&a, &saved.event.uid)?;
            return Ok(saved.event.uid);
        }
        // No calendar here: the invitation alone, by mail.
        let domain = a.email.rsplit('@').next().unwrap_or("picacho");
        event.uid = format!("{}@{domain}", uuid::Uuid::new_v4());
        self.mail_invitation(&a, &event)?;
        Ok(event.uid)
    }

    /// Reads replies to the open polls, settles those whose answers are
    /// in, and sends the invitations of those set to.
    pub fn check_meeting_polls(&self) -> Result<PollCheck> {
        let now = chrono::Utc::now().timestamp();
        let open: Vec<Poll> = self
            .meeting_polls()
            .into_iter()
            .filter(|p| matches!(p.state, State::Open))
            .collect();
        let stale_claim = |p: &Poll| matches!(p.state, State::Scheduling { since, .. } if now - since > CLAIM_FOR);
        if open.is_empty() && !self.meeting_polls().iter().any(stale_claim) {
            return Ok(PollCheck::default());
        }
        // Read before the transaction: replies, and when you're busy then.
        let accounts = self.store.accounts()?;
        let mut found = Vec::new();
        for p in &open {
            let Some(a) = accounts.iter().find(|a| a.id == p.account) else {
                continue;
            };
            let replies = self.poll_replies(a, p)?;
            let busy = self.busy_between(
                p.slots.first().copied().unwrap_or(now),
                p.slots.last().copied().unwrap_or(now) + p.length,
            );
            found.push((p.id.clone(), replies, busy));
        }
        let (mut check, to_schedule) = self.update_polls(|polls| {
            let mut check = PollCheck::default();
            let mut to_schedule: Vec<(Poll, usize)> = Vec::new();
            for (id, replies, busy) in found {
                // Still open as it is now: another process may have moved on.
                let Some(p) = polls
                    .iter_mut()
                    .find(|p| p.id == id && matches!(p.state, State::Open))
                else {
                    continue;
                };
                for (voter, at, answers) in replies {
                    if p.record(&voter, at, answers) {
                        check.answers += 1;
                    }
                }
                if !p.settled(now) {
                    continue;
                }
                match p.best(now, &busy) {
                    None => {
                        p.state = State::NoTime;
                        check.no_time.push(p.title.clone());
                    }
                    Some(slot) if p.auto_send => {
                        p.state = State::Scheduling { slot, since: now };
                        to_schedule.push((p.clone(), slot));
                    }
                    Some(slot) => {
                        p.state = State::Ready { slot };
                        check.ready.push(p.title.clone());
                    }
                }
            }
            // A claim whose process went away: for you to pick again.
            for p in polls.iter_mut().filter(|p| stale_claim(p)) {
                if let State::Scheduling { slot, .. } = p.state {
                    p.state = State::Ready { slot };
                }
            }
            (check, to_schedule)
        })?;
        for (poll, slot) in to_schedule {
            match self.finish_scheduling(&poll, slot) {
                Ok(_) => check.scheduled.push(poll.title.clone()),
                Err(e) => check.failed.push((poll.title.clone(), format!("{e:#}"))),
            }
        }
        Ok(check)
    }

    /// Ballots in the replies to `p` downloaded to account `a`: (voter,
    /// when, answers), oldest first.
    fn poll_replies(&self, a: &Account, p: &Poll) -> Result<Vec<Reply>> {
        let since = p.created - SKEW;
        let token = format!("(#{})", p.id);
        let own = own_addresses(a);
        let mut ids: Vec<String> =
            self.store
                .messages_with_subject(&a.id, &token, since, MOST_REPLIES)?;
        ids.sort();
        ids.dedup();
        let mut out = Vec::new();
        for m in self.store.messages_by_ids(&ids)?.into_values() {
            let from = m.from.trim().to_lowercase();
            if m.pending
                || matches!(m.folder, Folder::Sent | Folder::Drafts)
                || own.contains(&from)
                || follow_up::automatic(&m)
                || id_in_subject(&m.subject).as_deref() != Some(p.id.as_str())
            {
                continue;
            }
            let text = match m.body.as_deref().filter(|b| !b.trim().is_empty()) {
                Some(body) => body.to_owned(),
                None => m
                    .html
                    .as_deref()
                    .map(crate::manage::summarize::text::html_new_text)
                    .unwrap_or_default(),
            };
            if let Some(answers) = read_ballot(&text, p.slots.len()) {
                out.push((from, m.date, answers));
            }
        }
        out.sort_by_key(|(_, at, _)| *at);
        Ok(out)
    }
}

#[cfg(test)]
#[path = "meeting_polls_tests.rs"]
mod meeting_polls_tests;
