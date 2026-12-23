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
//! The poll's message also carries it as a VPOLL (draft-ietf-calext-vpoll,
//! `poll.ics`, `Poll::vpoll`): calendar apps that know polls let people
//! vote there, and their REPLY (each time's RESPONSE, its POLL-ITEM-ID the
//! time's number) counts as a ballot where the reply's text has none, for
//! the voter who sent it alone.
//!
//! Polls others send (a VPOLL REQUEST) are voted on from the reader's card
//! (`vote_in_poll`): a REPLY to the poll's owner with a VOTE for each
//! choice, the last votes sent remembered by the poll's UID
//! (`poll_votes`).
//!
//! The window and the background monitor may both check: every change is
//! one transaction under the database's write lock (`update_polls`), and a
//! poll being scheduled is claimed there first (`State::Scheduling`), so
//! only one process sends it; a claim older than `CLAIM_FOR` is left for
//! the person to pick.
use super::*;
use crate::sync::ical::{self, Event, vpoll};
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
/// Preference holding the votes sent in others' polls (JSON, by poll UID).
const VOTES_SENT: &str = "meeting_poll_votes";
/// Most polls whose votes are remembered: the oldest go first.
const MOST_VOTES_SENT: usize = 200;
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

/// A reply's ballot: who, when, their answers, and whether it came from
/// a calendar app (a VPOLL REPLY).
type Reply = (String, i64, Vec<Option<Answer>>, bool);

/// A request for a poll again (a VPOLL REFRESH): its Message-ID, and who.
type Refresh = (String, String);

/// Most REFRESH requests remembered as answered, per poll.
const MOST_REFRESHED: usize = 200;

/// One person's answers, a time each (`None`: not answered).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ballot {
    /// Lowercase address.
    pub voter: String,
    /// When the reply it came in was sent.
    pub at: i64,
    pub answers: Vec<Option<Answer>>,
    /// It came from a calendar app (a VPOLL REPLY): the poll's outcome
    /// goes back to it as a VPOLL too.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub by_calendar: bool,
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
    /// The messages asking for the poll again (a VPOLL REFRESH) already
    /// answered: their Message-IDs.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub refreshed: Vec<String>,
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
    #[cfg(test)]
    pub fn record(&mut self, voter: &str, at: i64, answers: Vec<Option<Answer>>) -> bool {
        self.record_from(voter, at, answers, false)
    }

    /// `record`, noting whether the ballot came from a calendar app.
    pub fn record_from(
        &mut self,
        voter: &str,
        at: i64,
        answers: Vec<Option<Answer>>,
        by_calendar: bool,
    ) -> bool {
        let voter = voter.trim().to_lowercase();
        if !self.attendees.contains(&voter) || answers.len() != self.slots.len() {
            return false;
        }
        match self.ballots.iter_mut().find(|b| b.voter == voter) {
            Some(b) if b.at > at || (b.at == at && b.answers == answers) => false,
            Some(b) => {
                b.at = at;
                b.answers = answers;
                b.by_calendar = by_calendar;
                true
            }
            None => {
                self.ballots.push(Ballot {
                    voter,
                    at,
                    answers,
                    by_calendar,
                });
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

    /// Its UID as a VPOLL: the same each time it's written, so replies
    /// are matched to it.
    pub fn vpoll_uid(&self) -> String {
        format!("picacho-poll-{}-{}", self.id, self.created)
    }

    /// The poll as a VPOLL (draft-ietf-calext-vpoll) for `organizer`
    /// (named `name`): a choice (`POLL-ITEM-ID` its number, 1 up) for each
    /// time, a voter for each person asked.
    pub fn vpoll(&self, organizer: &str, name: &str) -> vpoll::Poll {
        let zone = self
            .zone()
            .map(|z| z.name().to_owned())
            .or_else(calendar::local_zone)
            .unwrap_or_default();
        vpoll::Poll {
            uid: self.vpoll_uid(),
            summary: self.title.clone(),
            description: self.notes.clone(),
            owner: Some(ical::Attendee {
                email: organizer.to_owned(),
                name: name.to_owned(),
                ..Default::default()
            }),
            status: "IN-PROCESS".into(),
            mode: "BASIC".into(),
            closes: Some(self.closes),
            items: self
                .slots
                .iter()
                .enumerate()
                .map(|(i, &start)| vpoll::Item {
                    id: i as u32 + 1,
                    event: Event {
                        uid: format!("{}-{}", self.vpoll_uid(), i + 1),
                        summary: self.title.clone(),
                        location: self.location.clone(),
                        start,
                        end: start + self.length,
                        tzid: zone.clone(),
                        ..Default::default()
                    },
                })
                .collect(),
            voters: self
                .attendees
                .iter()
                .map(|a| vpoll::Voter {
                    address: a.clone(),
                    ..Default::default()
                })
                .collect(),
            ..Default::default()
        }
    }

    /// The poll as a VPOLL decided at time `slot` (STATUS CONFIRMED,
    /// POLL-WINNER its number, §4.5), for `organizer`.
    pub fn vpoll_decided(&self, organizer: &str, name: &str, slot: usize) -> vpoll::Poll {
        vpoll::Poll {
            status: "CONFIRMED".into(),
            winner: Some(slot as u32 + 1),
            sequence: 1,
            ..self.vpoll(organizer, name)
        }
    }

    /// The answers a VPOLL REPLY from `voter` gives this poll: each time's
    /// vote, by its number; `None` where the reply isn't one to it, isn't
    /// the voter's own, or votes on nothing.
    pub fn ballot_in(&self, reply: &vpoll::Poll, voter: &str) -> Option<Vec<Option<Answer>>> {
        if reply.uid != self.vpoll_uid() {
            return None;
        }
        // A voter answers for themselves alone (§4.3): another's votes in
        // their reply don't count.
        let theirs = reply.voter(voter)?;
        let answers: Vec<Option<Answer>> = (0..self.slots.len())
            .map(|i| {
                theirs
                    .vote_on(i as u32 + 1)
                    .map(|v| match vpoll::Choice::of(v.response) {
                        vpoll::Choice::Yes => Answer::Yes,
                        vpoll::Choice::Maybe => Answer::Maybe,
                        vpoll::Choice::No => Answer::No,
                    })
            })
            .collect();
        answers.iter().any(Option::is_some).then_some(answers)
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

/// Votes sent in a poll someone else runs: the poll's UID and SEQUENCE,
/// and each choice's RESPONSE.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct VotesSent {
    pub uid: String,
    pub sequence: u32,
    /// (POLL-ITEM-ID, RESPONSE).
    pub votes: Vec<(u32, u8)>,
    pub at: i64,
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
            refreshed: Vec::new(),
        };
        let (subject, (body, html)) =
            crate::i18n::in_outgoing(|| (poll.subject(), poll.message(&a.email, &a.name)));
        let mut draft = Draft {
            id: uuid::Uuid::new_v4().to_string(),
            account: a.id.clone(),
            to: poll.attendees.join(", "),
            subject,
            body,
            formatted: true,
            html,
            ..Draft::default()
        };
        // The poll for calendar apps that let people vote (VPOLL), as a
        // file beside the text, gone once sent.
        let files = self.draft_files(&draft.id);
        let ics = files.join("poll.ics");
        let request = vpoll::request(&poll.vpoll(&a.email, &a.name), false);
        crate::sys::fs::create_dir_all(&files)?;
        let sent = crate::manage::sealed_files::write(&ics, request.as_bytes()).and_then(|()| {
            draft.attachments.push(ics.clone());
            self.send(&a, &draft)
        });
        let _ = crate::sys::fs::remove_dir_all(&files);
        sent?;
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
        // Those who voted from a calendar app hear the outcome there too.
        if sent.is_ok()
            && let Err(e) = self.confirm_poll(poll, slot)
        {
            eprintln!("Picacho: a poll's outcome wasn't sent to calendar apps: {e:#}");
        }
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

    /// Sends poll `poll`'s VPOLL to `to`, from its account: as it is, or
    /// decided at `decided` (STATUS CONFIRMED and POLL-WINNER).
    fn send_vpoll(&self, poll: &Poll, to: &[String], decided: Option<usize>) -> Result<()> {
        if to.is_empty() {
            return Ok(());
        }
        let a = self
            .store
            .accounts()?
            .into_iter()
            .find(|a| a.id == poll.account)
            .with_context(|| t!("meetings-poll-no-account"))?;
        let v = match decided {
            Some(slot) => poll.vpoll_decided(&a.email, &a.name, slot),
            None => poll.vpoll(&a.email, &a.name),
        };
        let request = vpoll::request(&v, false);
        let (subject, text) = crate::i18n::in_outgoing(|| {
            let text = match decided {
                Some(slot) => format!(
                    "{}\r\n",
                    t!(
                        "outgoing-poll-decided",
                        poll = poll.title.as_str(),
                        when = poll.slot_text(slot)
                    )
                ),
                None => poll.message(&a.email, &a.name).0,
            };
            (poll.subject(), text)
        });
        let raw = calendar::imip(
            &a.email, &a.name, to, &subject, &text, "REQUEST", &request, "",
        );
        for person in to {
            self.send_raw(&a, &a.email, person, &raw)?;
        }
        Ok(())
    }

    /// Tells those who voted in `poll` from a calendar app that it was
    /// decided at `slot`.
    fn confirm_poll(&self, poll: &Poll, slot: usize) -> Result<()> {
        let to: Vec<String> = poll
            .ballots
            .iter()
            .filter(|b| b.by_calendar)
            .map(|b| b.voter.clone())
            .collect();
        self.send_vpoll(poll, &to, Some(slot))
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
            let (replies, refreshes) = self.poll_replies(a, p)?;
            let busy = self.busy_between(
                p.slots.first().copied().unwrap_or(now),
                p.slots.last().copied().unwrap_or(now) + p.length,
            );
            found.push((p.id.clone(), replies, refreshes, busy));
        }
        let (mut check, to_schedule, to_refresh) = self.update_polls(|polls| {
            let mut check = PollCheck::default();
            let mut to_schedule: Vec<(Poll, usize)> = Vec::new();
            let mut to_refresh: Vec<(Poll, Vec<String>)> = Vec::new();
            for (id, replies, refreshes, busy) in found {
                // Still open as it is now: another process may have moved on.
                let Some(p) = polls
                    .iter_mut()
                    .find(|p| p.id == id && matches!(p.state, State::Open))
                else {
                    continue;
                };
                // Asked for again (REFRESH): claimed here, so one process
                // sends it once.
                let mut again = Vec::new();
                for (message_id, voter) in refreshes {
                    if !p.refreshed.contains(&message_id) {
                        p.refreshed.push(message_id);
                        if !again.contains(&voter) {
                            again.push(voter);
                        }
                    }
                }
                if p.refreshed.len() > MOST_REFRESHED {
                    let extra = p.refreshed.len() - MOST_REFRESHED;
                    p.refreshed.drain(..extra);
                }
                if !again.is_empty() {
                    to_refresh.push((p.clone(), again));
                }
                for (voter, at, answers, by_calendar) in replies {
                    if p.record_from(&voter, at, answers, by_calendar) {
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
            (check, to_schedule, to_refresh)
        })?;
        for (poll, to) in to_refresh {
            if let Err(e) = self.send_vpoll(&poll, &to, None) {
                eprintln!("Picacho: a poll asked for again wasn't sent: {e:#}");
            }
        }
        for (poll, slot) in to_schedule {
            match self.finish_scheduling(&poll, slot) {
                Ok(_) => check.scheduled.push(poll.title.clone()),
                Err(e) => check.failed.push((poll.title.clone(), format!("{e:#}"))),
            }
        }
        Ok(check)
    }

    /// The votes last sent in poll `uid` from here, if any.
    pub fn poll_votes(&self, uid: &str) -> Option<VotesSent> {
        let all: Vec<VotesSent> = self
            .store
            .preference(VOTES_SENT)
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default();
        all.into_iter().find(|v| v.uid == uid)
    }

    /// Votes in the poll (a VPOLL REQUEST) message `m` brought to account
    /// `a`: a REPLY to its owner, from whichever of the account's addresses
    /// it asks (else the account's own), with `votes` (POLL-ITEM-ID, yes,
    /// maybe or no) on its choices. A RESPONSE sent before for a choice
    /// whose answer is the same is kept as it was (§5.4.7). With
    /// `share_busy`, where the poll takes it (ACCEPT-RESPONSE VFREEBUSY,
    /// §4.6), your busy times over its choices go too. Remembered, and
    /// returned as remembered.
    pub fn vote_in_poll(
        &self,
        a: &Account,
        m: &Mail,
        votes: &[(u32, vpoll::Choice)],
        share_busy: bool,
    ) -> Result<VotesSent> {
        let cal = self
            .invitation(a, m)?
            .with_context(|| t!("meetings-no-poll-in-message"))?;
        let poll = cal
            .polls
            .into_iter()
            .next()
            .with_context(|| t!("meetings-no-poll-in-message"))?;
        ensure!(
            !matches!(poll.status.as_str(), "CANCELLED") && cal.method != "CANCEL",
            t!("meetings-poll-was-cancelled")
        );
        ensure!(!poll.closed(), t!("meetings-poll-is-closed"));
        // §6: only BASIC mode's votes (one choice wins) are known here.
        ensure!(poll.mode == "BASIC", t!("meetings-poll-other-mode"));
        let busy = (share_busy && poll.accepts_busy())
            .then(|| poll.span())
            .flatten()
            .map(|(from, to)| self.busy_between(from, to));
        ensure!(
            !votes.is_empty() || busy.is_some(),
            t!("meetings-vote-first")
        );
        let owner = poll
            .owner
            .clone()
            .filter(|o| o.email.contains('@'))
            .with_context(|| t!("manage-calendar-this-invitation-doesnt-say-who-to"))?;
        let mut mine: Vec<(String, String)> = vec![(a.email.clone(), a.name.clone())];
        mine.extend(
            a.identities
                .iter()
                .map(|i| (i.email.trim().to_owned(), i.name.clone())),
        );
        let (me, my_name) = mine
            .iter()
            .find(|(e, _)| poll.voter(e).is_some())
            .cloned()
            .unwrap_or_else(|| mine[0].clone());
        let before = self.poll_votes(&poll.uid);
        let kept: Vec<(u32, u8)> = votes
            .iter()
            .filter(|(id, _)| poll.item(*id).is_some())
            .take(vpoll::MAX_ITEMS)
            .map(|&(id, choice)| {
                let earlier = before
                    .as_ref()
                    .and_then(|b| b.votes.iter().find(|(i, _)| *i == id))
                    .map(|(_, r)| *r)
                    .filter(|r| vpoll::Choice::of(*r) == choice);
                (id, earlier.unwrap_or_else(|| choice.response()))
            })
            .collect();
        ensure!(
            !kept.is_empty() || busy.is_some(),
            t!("meetings-vote-first")
        );
        let reply = vpoll::reply_with_busy(
            &poll,
            &me,
            &my_name,
            &kept
                .iter()
                .map(|&(item, response)| vpoll::Vote {
                    item,
                    response,
                    ..Default::default()
                })
                .collect::<Vec<_>>(),
            busy.as_deref(),
        )?;
        let (subject, text) = crate::i18n::in_outgoing(|| {
            (
                t!("outgoing-poll-votes", poll = poll.summary.as_str()),
                format!(
                    "{}\r\n",
                    t!(
                        "outgoing-voted-in-poll",
                        name = if my_name.trim().is_empty() {
                            me.as_str()
                        } else {
                            my_name.as_str()
                        },
                        poll = poll.summary.as_str()
                    )
                ),
            )
        });
        let raw = calendar::imip(
            &me,
            &my_name,
            std::slice::from_ref(&owner.email),
            &subject,
            &text,
            "REPLY",
            &reply,
            &m.message_id,
        );
        self.send_raw(a, &me, &owner.email, &raw)?;
        let sent = VotesSent {
            uid: poll.uid.clone(),
            sequence: poll.sequence,
            votes: kept,
            at: chrono::Utc::now().timestamp(),
        };
        let kept = sent.clone();
        self.store.update_preference(VOTES_SENT, |current| {
            let mut all: Vec<VotesSent> = current
                .as_deref()
                .and_then(|s| serde_json::from_str(s).ok())
                .unwrap_or_default();
            all.retain(|v| v.uid != kept.uid);
            all.push(kept);
            if all.len() > MOST_VOTES_SENT {
                all.sort_by_key(|v| std::cmp::Reverse(v.at));
                all.truncate(MOST_VOTES_SENT);
            }
            (serde_json::to_string(&all).ok().or(current), ())
        })?;
        Ok(sent)
    }

    /// Ballots in the replies to `p` downloaded to account `a`: (voter,
    /// when, answers, from a calendar app), oldest first; and the requests
    /// for the poll again (a VPOLL REFRESH, §7.3.6) from its people:
    /// (Message-ID, who).
    fn poll_replies(&self, a: &Account, p: &Poll) -> Result<(Vec<Reply>, Vec<Refresh>)> {
        let since = p.created - SKEW;
        let token = format!("(#{})", p.id);
        let own = own_addresses(a);
        let mut ids: Vec<String> =
            self.store
                .messages_with_subject(&a.id, &token, since, MOST_REPLIES)?;
        ids.sort();
        ids.dedup();
        let mut out = Vec::new();
        let mut refreshes = Vec::new();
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
                out.push((from, m.date, answers, false));
                continue;
            }
            // A calendar app's vote (a VPOLL REPLY), where the text says
            // none: looked for only in mail with a calendar part, as the
            // reader does, since it may mean downloading the message.
            let likely = m.has_attachments
                || m.attachments()
                    .iter()
                    .any(|x| ical::is_calendar_part(&x.mime, &x.name))
                || m.body
                    .as_deref()
                    .is_some_and(|b| b.contains("BEGIN:VCALENDAR"));
            if !likely {
                continue;
            }
            let Some(cal) = self.invitation(a, &m).ok().flatten() else {
                continue;
            };
            match cal.method.as_str() {
                "REPLY" => {
                    if let Some(answers) = cal.polls.iter().find_map(|v| p.ballot_in(v, &from)) {
                        out.push((from, m.date, answers, true));
                    }
                }
                "REFRESH"
                    if p.attendees.contains(&from)
                        && cal.polls.iter().any(|v| v.uid == p.vpoll_uid())
                        && !m.message_id.is_empty() =>
                {
                    refreshes.push((m.message_id.clone(), from));
                }
                _ => {}
            }
        }
        out.sort_by_key(|(_, at, ..)| *at);
        Ok((out, refreshes))
    }
}

#[cfg(test)]
#[path = "meeting_polls_tests.rs"]
mod meeting_polls_tests;
